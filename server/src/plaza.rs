//! Explicit, site-wide sharing. Staged chunks are scoped to a session and
//! identity. Only verified, published files are readable by other sessions.
use super::*;
#[path = "../../src/limits.rs"]
mod limits;
const CHUNK: usize = 2 * 1024 * 1024;
const FULL: Error = (507, "站点附件容量不足，原件仍在你的设备上。");
const ABSENT: Error = (404, "找不到这条分享。");
pub fn schema(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS uploads(
      id INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL, digest TEXT NOT NULL,
      total INTEGER NOT NULL, received INTEGER NOT NULL, touched INTEGER NOT NULL,
      verified INTEGER NOT NULL DEFAULT 0, UNIQUE(owner,digest));
    CREATE TABLE IF NOT EXISTS pieces(
      file INTEGER REFERENCES uploads(id) ON DELETE CASCADE, pos INTEGER, data BLOB NOT NULL, PRIMARY KEY(file,pos));
    CREATE TABLE IF NOT EXISTS shares(
      id INTEGER PRIMARY KEY AUTOINCREMENT, space INTEGER NOT NULL, file INTEGER REFERENCES uploads(id),
      nick TEXT NOT NULL, caption TEXT NOT NULL, name TEXT NOT NULL, mime TEXT NOT NULL, thumb TEXT NOT NULL,
      created INTEGER NOT NULL, nonce TEXT NOT NULL, UNIQUE(file,nonce));
    CREATE INDEX IF NOT EXISTS share_list ON shares(space,id);")
}
pub fn used(c: &Connection, t: i64) -> Result<i64> {
    c.execute(
        "DELETE FROM uploads WHERE verified=0 AND touched<?",
        [t - 86400],
    )
    .map_err(|_| DB)?;
    c.query_row("SELECT (SELECT coalesce(sum(length(payload)),0) FROM media) + (SELECT coalesce(sum(received),0) FROM uploads)",[],|r|r.get(0)).map_err(|_|DB)
}
fn file_info(v: &Value) -> Result<(&str, i64, &str)> {
    let digest = field(v, "digest", 64)?;
    let mime = field(v, "type", 32)?;
    let size = v["size"].as_i64().ok_or(INVALID)?;
    if !(mime.starts_with("image/") || mime.starts_with("video/"))
        || !(1..=limits::attachment_limit(mime) as i64).contains(&size)
        || digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(INVALID);
    }
    Ok((digest, size, mime))
}
fn verify(c: &Connection, id: i64, digest: &str) -> Result<bool> {
    let mut hash = Sha256::new();
    let mut stmt = c
        .prepare("SELECT data FROM pieces WHERE file=? ORDER BY pos")
        .map_err(|_| DB)?;
    let mut rows = stmt.query([id]).map_err(|_| DB)?;
    while let Some(row) = rows.next().map_err(|_| DB)? {
        hash.update(row.get_ref(0).map_err(|_| DB)?.as_blob().map_err(|_| DB)?);
    }
    Ok(format!("{:x}", hash.finalize()) == digest)
}
pub fn action(
    c: &mut Connection,
    op: &str,
    who: &str,
    v: &Value,
    time: i64,
    budget: i64,
) -> Result<Value> {
    let space = v["space"].as_i64().ok_or(INVALID)?;
    if op == "gallery" {
        let mut stmt=c.prepare("SELECT s.id,nick,caption,name,mime,created,digest,total,owner=?,thumb FROM shares s JOIN uploads u ON u.id=s.file WHERE space=? AND s.id<? ORDER BY s.id DESC LIMIT 25").map_err(|_|DB)?;
        let rows=stmt.query_map(params![who,space,v["before"].as_i64().unwrap_or(i64::MAX)],|r|Ok(json!({
            "id":r.get::<_,i64>(0)?,"nick":r.get::<_,String>(1)?,"text":r.get::<_,String>(2)?,"name":r.get::<_,String>(3)?,"type":r.get::<_,String>(4)?,"created":r.get::<_,i64>(5)?,"digest":r.get::<_,String>(6)?,"size":r.get::<_,i64>(7)?,"mine":r.get::<_,bool>(8)?,"thumb":r.get::<_,String>(9)?
        }))).map_err(|_|DB)?;
        return Ok(json!({"posts":rows.collect::<rusqlite::Result<Vec<_>>>().map_err(|_|DB)?}));
    }
    let tx = c.transaction().map_err(|_| DB)?;
    if op == "unshare" {
        let id = v["id"].as_i64().ok_or(INVALID)?;
        let file:i64=tx.query_row("SELECT file FROM shares s JOIN uploads u ON u.id=s.file WHERE s.id=? AND owner=? AND space=?",params![id,who,space],|r|r.get(0)).optional().map_err(|_|DB)?.ok_or(ABSENT)?;
        tx.execute("DELETE FROM shares WHERE id=?", [id])
            .map_err(|_| DB)?;
        tx.execute(
            "DELETE FROM uploads WHERE id=? AND NOT EXISTS(SELECT 1 FROM shares WHERE file=?)",
            [file, file],
        )
        .map_err(|_| DB)?;
        tx.commit().map_err(|_| DB)?;
        return Ok(json!({}));
    }
    let (digest, size, mime) = file_info(v)?;
    if op == "stage" {
        let bytes = used(&tx, time)?;
        tx.execute(
            "INSERT OR IGNORE INTO uploads(owner,digest,total,received,touched) VALUES(?,?,?,0,?)",
            params![who, digest, size, time],
        )
        .map_err(|_| DB)?;
        let offset: i64 = tx
            .query_row(
                "SELECT received FROM uploads WHERE owner=? AND digest=? AND total=?",
                params![who, digest, size],
                |r| r.get(0),
            )
            .optional()
            .map_err(|_| DB)?
            .ok_or(INVALID)?;
        if offset < size && bytes + size - offset > budget {
            return Err(FULL);
        }
        tx.commit().map_err(|_| DB)?;
        return Ok(json!({"offset":offset,"chunk":CHUNK}));
    }
    if op != "share" {
        return Err(INVALID);
    }
    let name = field(v, "name", 100)?;
    let nick = field(v, "nick", 50)?;
    let nonce = field(v, "nonce", 80)?;
    let thumb = v["thumb"].as_str().unwrap_or("");
    if thumb.len() > 3500
        || !thumb
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
    {
        return Err(INVALID);
    }
    let caption = v["text"].as_str().unwrap_or("").trim();
    if name.contains(['/', '\\']) || caption.chars().count() > 500 {
        return Err(INVALID);
    }
    let (file,verified):(i64,bool)=tx.query_row("SELECT id,verified FROM uploads WHERE owner=? AND digest=? AND total=? AND received=total",params![who,digest,size],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|_|DB)?.ok_or(INVALID)?;
    if !verified {
        if !verify(&tx, file, digest)? {
            tx.execute("DELETE FROM uploads WHERE id=?", [file])
                .map_err(|_| DB)?;
            tx.commit().map_err(|_| DB)?;
            return Err((422, "校验未通过，请重新上传原件。"));
        }
        tx.execute("UPDATE uploads SET verified=1 WHERE id=?", [file])
            .map_err(|_| DB)?;
    }
    tx.execute("INSERT OR IGNORE INTO shares(space,file,nick,caption,name,mime,thumb,created,nonce) VALUES(?,?,?,?,?,?,?,?,?)",params![space,file,nick,caption,name,mime,thumb,time,nonce]).map_err(|_|DB)?;
    tx.commit().map_err(|_| DB)?;
    Ok(json!({}))
}
pub fn chunk(
    c: &mut Connection,
    who: &str,
    v: &Value,
    data: &[u8],
    time: i64,
    budget: i64,
) -> Result<Value> {
    let (digest, size, _) = file_info(v)?;
    let pos = v["offset"].as_i64().ok_or(INVALID)?;
    let tx = c.transaction().map_err(|_| DB)?;
    let bytes = used(&tx, time)?;
    let id:i64=tx.query_row("SELECT id FROM uploads WHERE owner=? AND digest=? AND total=? AND received=? AND verified=0", params![who,digest,size,pos],|r|r.get(0)).optional().map_err(|_|DB)?.ok_or((409,"进度已变，请重新选择同一文件续传。"))?;
    if data.is_empty() || data.len() as i64 != (size - pos).min(CHUNK as i64) {
        return Err(INVALID);
    }
    let next = pos + data.len() as i64;
    if bytes + data.len() as i64 > budget {
        return Err(FULL);
    }
    tx.execute("INSERT INTO pieces VALUES(?,?,?)", params![id, pos, data])
        .map_err(|_| DB)?;
    tx.execute(
        "UPDATE uploads SET received=?,touched=? WHERE id=?",
        params![next, time, id],
    )
    .map_err(|_| DB)?;
    tx.commit().map_err(|_| DB)?;
    Ok(json!({"offset":next}))
}
pub fn read(c: &Connection, v: &Value) -> Result<Vec<u8>> {
    let id = v["id"].as_i64().ok_or(INVALID)?;
    let space = v["space"].as_i64().ok_or(INVALID)?;
    let pos = v["offset"].as_i64().ok_or(INVALID)?;
    c.query_row("SELECT data FROM pieces p JOIN shares s ON s.file=p.file WHERE s.id=? AND space=? AND pos=?",params![id,space,pos],|r|r.get(0)).optional().map_err(|_|DB)?.ok_or(ABSENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload(bytes: &[u8]) -> Value {
        json!({"digest":format!("{:x}",Sha256::digest(bytes)),"name":"a.png","size":bytes.len(),
               "space":0,"offset":0,"type":"image/png","nonce":"once","nick":"小满"})
    }

    #[test]
    fn incomplete_or_corrupt_files_never_reach_the_feed() {
        let mut c = db(std::path::Path::new(":memory:")).unwrap();
        let file = upload(b"abc");
        let read_one = json!({"id":1,"space":0,"offset":0});
        assert_eq!(action(&mut c, "stage", "alice", &file, 1, 2), Err(FULL));
        action(&mut c, "stage", "alice", &file, 1, 3).unwrap();
        assert!(chunk(&mut c, "bob", &file, b"abc", 2, 3).is_err());
        assert_eq!(chunk(&mut c, "alice", &file, b"ab", 2, 3), Err(INVALID));
        assert!(action(&mut c, "share", "alice", &file, 2, 3).is_err());
        chunk(&mut c, "alice", &file, b"bad", 3, 3).unwrap();
        assert!(read(&c, &read_one).is_err());
        assert_eq!(
            action(&mut c, "share", "alice", &file, 4, 3).unwrap_err().0,
            422
        );
        assert_eq!(used(&c, 5).unwrap(), 0);
        assert!(read(&c, &read_one).is_err());
        action(&mut c, "stage", "alice", &file, 6, 3).unwrap();
        chunk(&mut c, "alice", &file, b"abc", 7, 3).unwrap();
        assert_eq!(used(&c, 86408).unwrap(), 0);
    }

    #[test]
    fn retry_and_owner_removal_preserve_other_shares() {
        let mut c = db(std::path::Path::new(":memory:")).unwrap();
        let mut file = upload(b"abc");
        action(&mut c, "stage", "alice", &file, 1, 3).unwrap();
        chunk(&mut c, "alice", &file, b"abc", 2, 3).unwrap();
        assert_eq!(
            action(&mut c, "stage", "alice", &file, 3, 3).unwrap()["offset"],
            3
        );
        for nonce in ["once", "once", "again"] {
            file["nonce"] = json!(nonce);
            action(&mut c, "share", "alice", &file, 4, 3).unwrap();
        }
        let posts = action(&mut c, "gallery", "bob", &file, 5, 3).unwrap();
        assert_eq!(posts["posts"].as_array().unwrap().len(), 2);
        assert_eq!(posts["posts"][0]["mine"], false);
        let mut msg = json!({"id":1,"space":1,"offset":0});
        assert_eq!(read(&c, &msg), Err(ABSENT));
        msg["space"] = json!(0);
        assert_eq!(read(&c, &msg).unwrap(), b"abc");
        assert_eq!(action(&mut c, "unshare", "bob", &msg, 5, 3), Err(ABSENT));
        action(&mut c, "unshare", "alice", &msg, 5, 3).unwrap();
        assert_eq!(read(&c, &msg), Err(ABSENT));
        assert_eq!(used(&c, 6).unwrap(), 3);
        msg["id"] = posts["posts"][0]["id"].clone();
        action(&mut c, "unshare", "alice", &msg, 7, 3).unwrap();
        assert_eq!(used(&c, 8).unwrap(), 0);
    }
}
