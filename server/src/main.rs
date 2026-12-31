//! Optional, single-instance service for shared groups. Local chats never enter this API.
mod files;
mod plaza;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fs,
    io::Read,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use tiny_http::{Header, Method, Request, Response, Server};

type Error = (u16, &'static str);
type Result<T> = std::result::Result<T, Error>;
const DB: Error = (500, "群服务暂时不可用。");
const INVALID: Error = (400, "请检查填写的内容。");
const DENIED: Error = (403, "请先加入这个群聊。");
const GONE: Error = (410, "这个群已到期。");
const MISSING: Error = (404, "未找到可用的群聊，请核对群号和站点。");
const LOGIN: Error = (401, "请填写这个站点的访问口令。");
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
fn token() -> Result<String> {
    let mut raw = [0u8; 32];
    getrandom::getrandom(&mut raw).map_err(|_| DB)?;
    Ok(raw.iter().map(|b| format!("{b:02x}")).collect())
}
fn hash(data: &str) -> String {
    format!("{:x}", Sha256::digest(data.as_bytes()))
}
fn field<'a>(v: &'a Value, key: &str, max: usize) -> Result<&'a str> {
    v[key]
        .as_str()
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && s.chars().count() <= max
                && !s
                    .chars()
                    .any(|ch| ch.is_control() && !(key == "text" && ch == '\n'))
        })
        .ok_or(INVALID)
}
fn code(v: &Value) -> Result<&str> {
    let n = field(v, "number", 6)?;
    if n.len() != 6 || n.starts_with('0') || !n.bytes().all(|c| c.is_ascii_digit()) {
        return Err(INVALID);
    }
    Ok(n)
}
fn db(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let c = Connection::open(path)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch("PRAGMA foreign_keys=ON;
    CREATE TABLE IF NOT EXISTS sessions(who TEXT PRIMARY KEY,until INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS rooms(code TEXT PRIMARY KEY,title TEXT NOT NULL,theme INTEGER NOT NULL,cap INTEGER NOT NULL,expires INTEGER NOT NULL,owner TEXT NOT NULL,revision INTEGER NOT NULL DEFAULT 1,closed INTEGER NOT NULL DEFAULT 0,nonce TEXT NOT NULL,UNIQUE(owner,nonce));
    CREATE TABLE IF NOT EXISTS previews(ticket TEXT PRIMARY KEY,code TEXT NOT NULL,who TEXT NOT NULL,revision INTEGER NOT NULL,until INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS preview_expiry ON previews(until);
    CREATE TABLE IF NOT EXISTS members(code TEXT REFERENCES rooms,who TEXT,nickname TEXT NOT NULL,cutoff INTEGER NOT NULL,PRIMARY KEY(code,who));
    CREATE INDEX IF NOT EXISTS member_groups ON members(who,code);
    CREATE TABLE IF NOT EXISTS notes(id INTEGER PRIMARY KEY,code TEXT REFERENCES rooms,who TEXT,body TEXT,created INTEGER,nonce TEXT,UNIQUE(code,who,nonce));
    CREATE INDEX IF NOT EXISTS note_page ON notes(code,id);")?;
    files::schema(&c)?;
    plaza::schema(&c)?;
    Ok(c)
}
fn membership(c: &Connection, n: &str, who: &str) -> Result<Option<i64>> {
    c.query_row(
        "SELECT cutoff FROM members WHERE code=? AND who=?",
        params![n, who],
        |r| r.get(0),
    )
    .optional()
    .map_err(|_| DB)
}
fn preview(c: &Connection, n: &str, who: &str, time: i64) -> Result<Value> {
    let (name, theme, limit, expires, owner, revision, closed): (
        String,
        i64,
        i64,
        i64,
        String,
        i64,
        bool,
    ) = c
        .query_row(
            "SELECT title,theme,cap,expires,owner,revision,closed FROM rooms WHERE code=?",
            [n],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            },
        )
        .optional()
        .map_err(|_| DB)?
        .ok_or(MISSING)?;
    if expires > 0 && expires <= time {
        return Err(GONE);
    }
    let joined = membership(c, n, who)?.is_some();
    if closed && !joined {
        return Err(MISSING);
    }
    let mut stmt = c
        .prepare("SELECT nickname FROM members WHERE code=? ORDER BY rowid")
        .map_err(|_| DB)?;
    let names = stmt
        .query_map([n], |r| r.get::<_, String>(0))
        .map_err(|_| DB)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|_| DB)?;
    Ok(
        json!({"number":n,"name":name,"theme":theme,"limit":limit,"expires":expires,
        "owner":owner==who,"joined":joined,"revision":revision,"members":names,"closed":closed}),
    )
}
fn add_member(c: &Connection, n: &str, who: &str, nick: &str) -> Result<()> {
    let cutoff: i64 = c
        .query_row(
            "SELECT coalesce(max(id),0) FROM notes WHERE code=?",
            [n],
            |r| r.get(0),
        )
        .map_err(|_| DB)?;
    c.execute(
        "INSERT INTO members VALUES(?,?,?,?)",
        params![n, who, nick, cutoff],
    )
    .map_err(|_| DB)?;
    Ok(())
}
fn create(c: &Connection, who: &str, v: &Value, time: i64) -> Result<Value> {
    let nonce = field(v, "nonce", 80)?;
    let previous: Option<String> = c
        .query_row(
            "SELECT code FROM rooms WHERE owner=? AND nonce=?",
            params![who, nonce],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| DB)?;
    if let Some(n) = previous {
        return preview(c, &n, who, time);
    }
    let name = field(v, "name", 32)?;
    let nick = field(v, "nick", 18)?;
    let limit = v["limit"]
        .as_i64()
        .filter(|n| (2..=12).contains(n))
        .ok_or(INVALID)?;
    let days = v["days"]
        .as_i64()
        .filter(|n| [0, 1, 7].contains(n))
        .ok_or(INVALID)?;
    let theme = v["theme"]
        .as_i64()
        .filter(|n| (0..6).contains(n))
        .ok_or(INVALID)?;
    let expires = if days == 0 { 0 } else { time + days * 86400 };
    for _ in 0..32 {
        let mut bytes = [0; 4];
        getrandom::getrandom(&mut bytes).map_err(|_| DB)?;
        let n = (100000 + u32::from_le_bytes(bytes) % 900000).to_string();
        if c.execute("INSERT OR IGNORE INTO rooms(code,title,theme,cap,expires,owner,nonce) VALUES(?,?,?,?,?,?,?)",params![n,name,theme,limit,expires,who,nonce]).map_err(|_|DB)?==1{
            add_member(c,&n,who,nick)?;
            return preview(c,&n,who,time);
        }
    }
    Err((503, "暂时无法分配新的群号。"))
}
fn operate(c: &Connection, action: &str, who: &str, v: &Value, time: i64) -> Result<Value> {
    if action == "create" {
        return create(c, who, v, time);
    }
    if action == "list" {
        let mut stmt=c.prepare("SELECT r.code,r.title,r.theme FROM members m JOIN rooms r ON r.code=m.code WHERE m.who=? AND (r.expires=0 OR r.expires>?) ORDER BY m.rowid DESC").map_err(|_|DB)?;
        let rows=stmt.query_map(params![who,time],|r|Ok(json!({"number":r.get::<_,String>(0)?,"name":r.get::<_,String>(1)?,"theme":r.get::<_,u8>(2)?}))).map_err(|_|DB)?.collect::<rusqlite::Result<Vec<_>>>().map_err(|_|DB)?;
        return Ok(json!({"rooms":rows}));
    }
    let n = code(v)?;
    let mut info = preview(c, n, who, time)?;
    if action == "preview" {
        if info["joined"] == false {
            let ticket = token()?;
            c.execute("DELETE FROM previews WHERE until<=?", [time])
                .map_err(|_| DB)?;
            c.execute(
                "INSERT INTO previews VALUES(?,?,?,?,?)",
                params![ticket, n, who, info["revision"].as_i64(), time + 600],
            )
            .map_err(|_| DB)?;
            info["ticket"] = json!(ticket);
        }
        return Ok(info);
    }
    if action == "join" {
        if info["joined"] == true {
            return Ok(info);
        }
        if v["revision"] != info["revision"] {
            return Err((409, "成员有变化，请重新查看后确认。"));
        }
        if info["members"].as_array().ok_or(DB)?.len() >= info["limit"].as_u64().ok_or(DB)? as usize
        {
            return Err((409, "群聊已满。"));
        }
        // A fresh preview belongs to this identity, group and membership revision.
        // The insert and ticket consumption commit together.
        if c.execute(
            "DELETE FROM previews WHERE ticket=? AND code=? AND who=? AND revision=? AND until>?",
            params![
                v["ticket"].as_str(),
                n,
                who,
                info["revision"].as_i64(),
                time
            ],
        )
        .map_err(|_| DB)?
            != 1
        {
            return Err((409, "请重新预览群资料，再决定是否加入。"));
        }
        let nick = field(v, "nick", 18)?;
        if info["members"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m == nick)
        {
            return Err((422, "群里已有同名成员，请换一个群昵称。"));
        }
        add_member(c, n, who, nick)?;
        c.execute("UPDATE rooms SET revision=revision+1 WHERE code=?", [n])
            .map_err(|_| DB)?;
        return preview(c, n, who, time);
    }
    let cutoff = membership(c, n, who)?.ok_or(DENIED)?;
    if action == "gate" {
        if info["owner"] != true {
            return Err(DENIED);
        }
        let closed = v["closed"].as_bool().ok_or(INVALID)?;
        c.execute(
            "UPDATE rooms SET closed=?,revision=revision+1 WHERE code=?",
            params![closed, n],
        )
        .map_err(|_| DB)?;
        return preview(c, n, who, time);
    }
    if action == "send" {
        let body = field(v, "text", 500)?;
        let nonce = field(v, "nonce", 80)?;
        c.execute(
            "INSERT OR IGNORE INTO notes(code,who,body,created,nonce) VALUES(?,?,?,?,?)",
            params![n, who, body, time, nonce],
        )
        .map_err(|_| DB)?;
    } else if action != "read" {
        return Err(MISSING);
    }
    let mut stmt=c.prepare("SELECT n.id,m.nickname,n.body,n.created,n.who=?,f.digest,f.name,f.mime,f.bytes FROM notes n JOIN members m ON n.code=m.code AND n.who=m.who LEFT JOIN note_files f ON f.note=n.id WHERE n.code=? AND n.id>? ORDER BY n.id DESC LIMIT 60").map_err(|_|DB)?;
    let mut rows=stmt.query_map(params![who,n,cutoff],|r|{
        let mut row=json!({"id":r.get::<_,i64>(0)?,"nick":r.get::<_,String>(1)?,"text":r.get::<_,String>(2)?,"created":r.get::<_,i64>(3)?,"mine":r.get::<_,bool>(4)?});
        if let Some(id)=r.get::<_,Option<String>>(5)?{
            row["file"]=json!({"id":id,"name":r.get::<_,String>(6)?,"type":r.get::<_,String>(7)?,"size":r.get::<_,i64>(8)?});
        }
        Ok(row)
    }).map_err(|_|DB)?.collect::<rusqlite::Result<Vec<_>>>().map_err(|_|DB)?;
    rows.reverse();
    Ok(json!({"group":info,"messages":rows}))
}
fn transact(c: &mut Connection, action: &str, who: &str, v: &Value, time: i64) -> Result<Value> {
    let tx = c
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| DB)?;
    let result = operate(&tx, action, who, v, time)?;
    tx.commit().map_err(|_| DB)?;
    Ok(result)
}
fn header<'a>(r: &'a Request, name: &'static str) -> Option<&'a str> {
    r.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}
fn respond(r: Request, status: u16, kind: &str, body: &[u8], cookie: Option<String>) {
    let mut resp = Response::from_data(body).with_status_code(status);
    for (key, value) in [
        ("Content-Type", kind),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("Referrer-Policy", "no-referrer"),
        ("X-Frame-Options", "DENY"),
        ("Permissions-Policy", "camera=(self), microphone=()"),
    ] {
        resp.add_header(Header::from_bytes(key, value).unwrap())
    }
    if let Some(value) = cookie {
        resp.add_header(Header::from_bytes("Set-Cookie", value).unwrap())
    }
    let _ = r.respond(resp);
}
#[derive(Default)]
struct Rates(HashMap<(String, String), (i64, u32)>);
impl Rates {
    fn check(&mut self, subject: String, action: &str, max: u32, time: i64) -> Result<()> {
        let bucket = time / 60;
        if self.0.len() > 1000 {
            self.0.retain(|_, (when, _)| *when == bucket)
        }
        let slot = self
            .0
            .entry((subject, action.into()))
            .or_insert((bucket, 0));
        if slot.0 != bucket {
            *slot = (bucket, 0)
        }
        slot.1 += 1;
        if slot.1 > max {
            return Err((429, "操作太频繁，请稍后再试。"));
        }
        Ok(())
    }
}
struct Site {
    media_limit: i64,
    origin: String,
    key: String,
    db: Connection,
    rates: Rates,
}
impl Site {
    fn session(&self, r: &Request, t: i64) -> Option<String> {
        let cname = if self.origin.starts_with("https://") {
            "__Host-ihw_member"
        } else {
            "ihw_member"
        };
        let id = header(r, "Cookie")
            .unwrap_or("")
            .split(';')
            .filter_map(|p| p.trim().split_once('='))
            .find(|(k, _)| *k == cname)
            .map(|(_, v)| hash(v));
        id.filter(|id| {
            self.db
                .query_row(
                    "SELECT 1 FROM sessions WHERE who=? AND until>?",
                    params![id, t],
                    |_| Ok(()),
                )
                .is_ok()
        })
    }
    fn api(&mut self, r: &mut Request) -> Result<(Value, Option<String>)> {
        if header(r, "Origin") != Some(self.origin.as_str())
            || header(r, "X-IHW") != Some("1")
            || header(r, "Content-Type") != Some("application/json")
        {
            return Err((403, "请从本站打开。"));
        }
        if r.body_length().unwrap_or(8193) > 8192 {
            return Err(INVALID);
        }
        let v: Value = serde_json::from_reader(r.as_reader().take(8193)).map_err(|_| INVALID)?;
        let a = r.url().strip_prefix("/groups/").ok_or(INVALID)?;
        let t = now();
        let secure = self.origin.starts_with("https://");
        let cname = if secure {
            "__Host-ihw_member"
        } else {
            "ihw_member"
        };
        let session = self.session(r, t);
        if a == "connect" {
            if session.is_some() {
                return Ok((json!({"ok":true}), None));
            }
            self.rates.check("instance".into(), "login", 30, t)?;
            if hash(field(&v, "key", 256)?) != self.key {
                return Err(LOGIN);
            }
            let value = token()?;
            self.db
                .execute(
                    "INSERT INTO sessions VALUES(?,?)",
                    params![hash(&value), t + 30 * 86400],
                )
                .map_err(|_| DB)?;
            return Ok((
                json!({"ok":true}),
                Some(format!(
                    "{cname}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age=2592000{}",
                    if secure { "; Secure" } else { "" }
                )),
            ));
        }
        let session = session.ok_or(LOGIN)?;
        let space = v["space"].as_u64().filter(|i| *i < 2).ok_or(INVALID)?;
        let who = hash(&format!("{session}/{space}"));
        if matches!(a, "gallery" | "stage" | "share" | "unshare") {
            self.rates.check(session, a, 60, t)?;
            return Ok((
                plaza::action(&mut self.db, a, &who, &v, t, self.media_limit)?,
                None,
            ));
        }
        let limit = match a {
            "preview" => 20,
            "join" => 12,
            "send" => 45,
            "create" => 10,
            "read" | "list" => 120,
            "gate" => 20,
            _ => return Err(MISSING),
        };
        self.rates.check(session, a, limit, t)?;
        Ok((transact(&mut self.db, a, &who, &v, t)?, None))
    }
}
fn main() -> std::result::Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let addr = env::var("IHW_BIND").unwrap_or_else(|_| "127.0.0.1:8798".into());
    let origin = env::var("IHW_ORIGIN")
        .unwrap_or_else(|_| format!("http://{addr}"))
        .trim_end_matches('/')
        .to_string();
    if !(origin.starts_with("https://")
        || origin.starts_with("http://127.0.0.1:")
        || origin.starts_with("http://localhost:"))
        || origin.split("://").nth(1).unwrap().contains('/')
    {
        return Err("IHW_ORIGIN must be the HTTPS site origin (HTTP only on loopback)".into());
    }
    let key = env::var("IHW_JOIN_KEY").map_err(|_| "Set IHW_JOIN_KEY (16–256 characters)")?;
    if !(16..=256).contains(&key.trim().chars().count()) {
        return Err("Set a site passphrase of 16–256 characters".into());
    }
    let dir = PathBuf::from(env::var_os("IHW_STATE").unwrap_or_else(|| "server/state".into()));
    fs::create_dir_all(&dir)?;
    let html = include_str!("../../product.html").replacen(
        "<html data-product",
        "<html data-shared data-product",
        1,
    );
    let media_limit = env::var("IHW_MEDIA_MIB")
        .unwrap_or_else(|_| "1024".into())
        .parse::<u32>()? as i64
        * 1024
        * 1024;
    let mut site = Site {
        media_limit,
        db: db(&dir.join("groups.sqlite"))?,
        origin: origin.clone(),
        key: hash(key.trim()),
        rates: Rates::default(),
    };
    let server = Server::http(&addr)?;
    println!("IHW group service • {origin}");
    for mut r in server.incoming_requests() {
        if *r.method() == Method::Get && matches!(r.url(), "/" | "/product.html" | "/index.html") {
            respond(r, 200, "text/html; charset=utf-8", html.as_bytes(), None);
            continue;
        }
        if *r.method() == Method::Post
            && matches!(
                r.url(),
                "/groups/upload" | "/groups/download" | "/groups/part" | "/groups/fetch"
            )
        {
            match site.media(&mut r) {
                Ok((kind, data)) => respond(r, 200, kind, &data, None),
                Err((status, msg)) => respond(
                    r,
                    status,
                    "application/json",
                    json!({"error":msg}).to_string().as_bytes(),
                    None,
                ),
            }
            continue;
        }
        let result = if *r.method() == Method::Post {
            site.api(&mut r)
        } else {
            Err(MISSING)
        };
        let (status, value, cookie) = match result {
            Ok((v, c)) => (200, v, c),
            Err((status, msg)) => (status, json!({"error":msg}), None),
        };
        respond(
            r,
            status,
            "application/json",
            value.to_string().as_bytes(),
            cookie,
        )
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seed() -> (Connection, String) {
        let mut c = db(std::path::Path::new(":memory:")).unwrap();
        let g = transact(
            &mut c,
            "create",
            "a",
            &json!({"name":"摄影小队","nick":"小满","theme":2,"limit":3,"days":1,"nonce":"new"}),
            100,
        )
        .unwrap();
        (c, g["number"].as_str().unwrap().to_owned())
    }
    fn review(c: &mut Connection, n: &str, who: &str, nick: &str) -> Value {
        let p = transact(c, "preview", who, &json!({"number":n}), 101).unwrap();
        assert!(p.get("messages").is_none());
        assert!(p.get("who").is_none());
        json!({"number":n,"nick":nick,"revision":p["revision"],"ticket":p["ticket"]})
    }
    #[test]
    fn preview_has_no_membership_side_effect_and_expires() {
        let (mut c, n) = seed();
        let invite = review(&mut c, &n, "b", "陈一");
        assert_eq!(membership(&c, &n, "b").unwrap(), None);
        assert_eq!(
            transact(&mut c, "join", "b", &invite, 702).unwrap_err().0,
            409
        );
        assert_eq!(
            transact(&mut c, "preview", "b", &invite, 86500).unwrap_err(),
            GONE
        );
    }
    #[test]
    fn revision_race_rechecks_the_roster_and_capacity() {
        let (mut c, n) = seed();
        let b = review(&mut c, &n, "b", "陈一");
        let old = review(&mut c, &n, "c", "小树");
        assert_eq!(transact(&mut c, "join", "c", &b, 102).unwrap_err().0, 409);
        for _ in 0..2 {
            let state = transact(&mut c, "join", "b", &b, 102).unwrap();
            assert_eq!(state["members"], json!(["小满", "陈一"]));
        }
        assert_eq!(transact(&mut c, "join", "c", &old, 102).unwrap_err().0, 409);
        let fresh = review(&mut c, &n, "c", "小树");
        transact(&mut c, "join", "c", &fresh, 103).unwrap();
        let full = review(&mut c, &n, "d", "小雨");
        assert_eq!(
            transact(&mut c, "join", "d", &full, 104).unwrap_err().0,
            409
        );
    }
    #[test]
    fn close_invalidates_old_previews_and_preserves_member_access() {
        let (mut c, n) = seed();
        let b = review(&mut c, &n, "b", "陈一");
        let v = json!({"number":n,"closed":true});
        assert_eq!(transact(&mut c, "gate", "b", &v, 102).unwrap_err(), DENIED);
        transact(&mut c, "gate", "a", &v, 102).unwrap();
        assert_eq!(
            transact(&mut c, "preview", "b", &v, 103).unwrap_err(),
            MISSING
        );
        assert_eq!(transact(&mut c, "join", "b", &b, 103).unwrap_err(), MISSING);
        assert!(transact(&mut c, "read", "a", &v, 103).is_ok());
        transact(
            &mut c,
            "gate",
            "a",
            &json!({"number":n,"closed":false}),
            104,
        )
        .unwrap();
        assert_eq!(transact(&mut c, "join", "b", &b, 105).unwrap_err().0, 409);
    }
    #[test]
    fn text_is_member_only_deduplicated_and_bounded_by_join() {
        let (mut c, n) = seed();
        let old = json!({"number":n,"nonce":"one","text":"入群前"});
        assert_eq!(
            transact(&mut c, "read", "b", &old, 101).unwrap_err(),
            DENIED
        );
        assert_eq!(
            transact(&mut c, "send", "b", &old, 101).unwrap_err(),
            DENIED
        );
        transact(&mut c, "send", "a", &old, 101).unwrap();
        let b = review(&mut c, &n, "b", "陈一");
        transact(&mut c, "join", "b", &b, 102).unwrap();
        for _ in 0..2 {
            transact(
                &mut c,
                "send",
                "a",
                &json!({"number":n,"nonce":"two","text":"入群后"}),
                103,
            )
            .unwrap();
        }
        let page = transact(&mut c, "read", "b", &b, 104).unwrap();
        let rows = page["messages"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["text"], "入群后");
    }
}
