//! Attachments are posted as a length-prefixed JSON header and a bounded
//! binary payload. Polling reads metadata only. Download always checks the note,
//! membership and join cutoff; a digest is never an access token.
use super::*;
const MAX: usize = 16 * 1024 * 1024;
const TOO_BIG: Error = (413, "单个附件不能超过 16 MiB。");
pub fn schema(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS media(digest TEXT PRIMARY KEY, payload BLOB NOT NULL);
    CREATE TABLE IF NOT EXISTS note_files(note INTEGER PRIMARY KEY REFERENCES notes(id),digest TEXT NOT NULL REFERENCES media(digest),name TEXT NOT NULL,mime TEXT NOT NULL,bytes INTEGER NOT NULL);")
}
fn allowed(c: &Connection, v: &Value, who: &str, time: i64) -> Result<i64> {
    let n = code(v)?;
    let cutoff = membership(c, n, who)?.ok_or(DENIED)?;
    let ends: i64 = c
        .query_row("SELECT expires FROM rooms WHERE code=?", [n], |r| r.get(0))
        .map_err(|_| DB)?;
    if ends != 0 && ends <= time {
        return Err(GONE);
    }
    Ok(cutoff)
}
fn put(
    c: &mut Connection,
    v: &Value,
    who: &str,
    time: i64,
    data: &[u8],
    budget: i64,
) -> Result<Value> {
    if data.is_empty() || data.len() > MAX {
        return Err(TOO_BIG);
    }
    let n = code(v)?;
    let name = field(v, "name", 100)?;
    let nonce = field(v, "nonce", 80)?;
    let mime = field(v, "type", 32)?;
    if name.contains(['/', '\\'])
        || !matches!(
            mime,
            "image/jpeg"
                | "image/png"
                | "image/webp"
                | "video/mp4"
                | "video/webm"
                | "video/quicktime"
                | "application/pdf"
                | "text/plain"
        )
    {
        return Err(INVALID);
    }
    let tx = c
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| DB)?;
    allowed(&tx, v, who, time)?;
    if tx
        .execute(
            "INSERT OR IGNORE INTO notes(code,who,body,created,nonce) VALUES(?,?,'',?,?)",
            params![n, who, time, nonce],
        )
        .map_err(|_| DB)?
        == 1
    {
        let note = tx.last_insert_rowid();
        let digest = format!("{:x}", Sha256::digest(data));
        let known: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM media WHERE digest=?)",
                [&digest],
                |r| r.get(0),
            )
            .map_err(|_| DB)?;
        if !known {
            let total = plaza::used(&tx, time)?;
            if total + data.len() as i64 > budget {
                return Err((507, "站点附件容量已满。"));
            }
            tx.execute("INSERT INTO media VALUES(?,?)", params![digest, data])
                .map_err(|_| DB)?;
        }
        tx.execute(
            "INSERT INTO note_files VALUES(?,?,?,?,?)",
            params![note, digest, name, mime, data.len()],
        )
        .map_err(|_| DB)?;
    }
    let result = operate(&tx, "read", who, v, time)?;
    tx.commit().map_err(|_| DB)?;
    Ok(result)
}
fn get(c: &Connection, v: &Value, who: &str, time: i64) -> Result<Vec<u8>> {
    let cutoff = allowed(c, v, who, time)?;
    let id = v["id"].as_i64().ok_or(INVALID)?;
    c.query_row("SELECT m.payload FROM notes n JOIN note_files f ON n.id=f.note JOIN media m ON f.digest=m.digest WHERE n.code=? AND n.id=? AND n.id>?",params![code(v)?,id,cutoff],|r|r.get(0)).optional().map_err(|_|DB)?.ok_or(MISSING)
}
impl Site {
    pub fn media(&mut self, r: &mut Request) -> Result<(&'static str, Vec<u8>)> {
        let board = matches!(r.url(), "/groups/part" | "/groups/fetch");
        let upload = matches!(r.url(), "/groups/upload" | "/groups/part");
        let mime = if upload {
            "application/octet-stream"
        } else {
            "application/json"
        };
        if header(r, "Origin") != Some(self.origin.as_str())
            || header(r, "X-IHW") != Some("1")
            || header(r, "Content-Type") != Some(mime)
        {
            return Err(DENIED);
        }
        let t = now();
        let session = self.session(r, t).ok_or(LOGIN)?;
        self.rates.check(
            session.clone(),
            if board {
                "transfer"
            } else if upload {
                "upload"
            } else {
                "download"
            },
            if board {
                1024
            } else if upload {
                12
            } else {
                60
            },
            t,
        )?;
        let size = r.body_length().ok_or(INVALID)?;
        if size > MAX + 8196 {
            return Err(TOO_BIG);
        }
        let reader = r.as_reader();
        let len = if upload {
            let mut prefix = [0; 4];
            reader.read_exact(&mut prefix).map_err(|_| INVALID)?;
            u32::from_be_bytes(prefix) as usize
        } else {
            size
        };
        if len > 8192 || size < len {
            return Err(INVALID);
        }
        let mut meta = vec![0; len];
        reader.read_exact(&mut meta).map_err(|_| INVALID)?;
        let v: Value = serde_json::from_slice(&meta).map_err(|_| INVALID)?;
        let space = v["space"].as_u64().filter(|i| *i < 2).ok_or(INVALID)?;
        let who = hash(&format!("{session}/{space}"));
        if upload {
            if !board {
                allowed(&self.db, &v, &who, t)?;
            }
            let bytes = size
                .checked_sub(len + 4)
                .filter(|n| *n > 0 && *n <= MAX)
                .ok_or(TOO_BIG)?;
            if board && bytes > 2 * 1024 * 1024 {
                return Err(INVALID);
            }
            let mut data = vec![0; bytes];
            reader.read_exact(&mut data).map_err(|_| INVALID)?;
            let result = if board {
                plaza::chunk(&mut self.db, &who, &v, &data, now(), self.media_limit)?
            } else {
                put(&mut self.db, &v, &who, now(), &data, self.media_limit)?
            };
            Ok(("application/json", result.to_string().into_bytes()))
        } else {
            Ok((
                "application/octet-stream",
                if board {
                    plaza::read(&self.db, &v)?
                } else {
                    get(&self.db, &v, &who, t)?
                },
            ))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_copy_per_content_and_no_history_for_new_members() {
        let mut c = db(std::path::Path::new(":memory:")).unwrap();
        let group = transact(
            &mut c,
            "create",
            "owner",
            &json!({"name":"一组","nick":"我","days":1,"theme":1,"limit":5,"nonce":"new"}),
            10,
        )
        .unwrap();
        let mut data =
            json!({"number":group["number"],"nonce":"f1","name":"a.mp4","type":"video/mp4"});
        let receipt = put(&mut c, &data, "owner", 11, b"example", 7).unwrap();
        let note = &receipt["messages"][0];
        assert_eq!(note["file"]["size"], 7);
        assert!(note.get("payload").is_none());
        data["id"] = note["id"].clone();
        assert_eq!(get(&c, &data, "owner", 12).unwrap(), b"example");
        assert_eq!(get(&c, &data, "other", 12).unwrap_err(), DENIED);
        add_member(&c, code(&data).unwrap(), "other", "你").unwrap();
        assert_eq!(get(&c, &data, "other", 13).unwrap_err(), MISSING);
        data["nonce"] = json!("f2");
        data["name"] = json!("b.mp4");
        let page = put(&mut c, &data, "owner", 14, b"example", 7).unwrap();
        data["id"] = page["messages"][1]["id"].clone();
        assert_eq!(get(&c, &data, "other", 14).unwrap(), b"example");
        assert_eq!(get(&c, &data, "owner", 90000).unwrap_err(), GONE);
        data["nonce"] = json!("f3");
        assert_eq!(
            put(&mut c, &data, "owner", 15, b"other", 7).unwrap_err().0,
            507
        );
        assert_eq!(
            c.query_row("SELECT count(*) FROM media", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            c.query_row("SELECT count(*) FROM notes", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            2
        );
    }
}
