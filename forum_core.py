"""Adapted from the TopSight research forum native_service and conversation_service."""
import contextlib, hashlib, hmac, json, os, secrets, sqlite3, time
from pathlib import Path
from cryptography.fernet import Fernet

SCHEMA = """
CREATE TABLE IF NOT EXISTS assistant_rooms(owner TEXT PRIMARY KEY,room_id INTEGER UNIQUE NOT NULL);
CREATE TABLE IF NOT EXISTS people(owner TEXT PRIMARY KEY,address TEXT UNIQUE NOT NULL,can_invite INTEGER NOT NULL,created INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS sessions(token_hash TEXT PRIMARY KEY,owner TEXT,expires INTEGER NOT NULL,last_seen INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS ix_sessions_owner_presence ON sessions(owner,last_seen,expires);
CREATE INDEX IF NOT EXISTS ix_sessions_expiry ON sessions(expires);
CREATE TABLE IF NOT EXISTS rooms(id INTEGER PRIMARY KEY,pair_hash TEXT UNIQUE NOT NULL,created INTEGER NOT NULL,updated INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS members(room_id INTEGER NOT NULL,owner TEXT NOT NULL,muted INTEGER NOT NULL DEFAULT 0,paused INTEGER NOT NULL DEFAULT 0,ai_consent INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(room_id,owner));
CREATE INDEX IF NOT EXISTS ix_members_owner ON members(owner,room_id);
CREATE TABLE IF NOT EXISTS messages(id INTEGER PRIMARY KEY,room_id INTEGER NOT NULL,author TEXT NOT NULL,body_cipher TEXT NOT NULL,created INTEGER NOT NULL,client_key TEXT NOT NULL,payload_hash TEXT NOT NULL,UNIQUE(author,client_key));
CREATE INDEX IF NOT EXISTS ix_messages_room ON messages(room_id,id);
CREATE INDEX IF NOT EXISTS ix_messages_rate ON messages(author,created);
CREATE TABLE IF NOT EXISTS limits(subject TEXT NOT NULL,kind TEXT NOT NULL,window INTEGER NOT NULL,count INTEGER NOT NULL,PRIMARY KEY(subject,kind));
CREATE TABLE IF NOT EXISTS group_settings(room_id INTEGER PRIMARY KEY,number INTEGER NOT NULL UNIQUE CHECK(number>=100000),capacity INTEGER NOT NULL DEFAULT 12 CHECK(capacity>=2 AND capacity<=12),avatar_preset TEXT NOT NULL DEFAULT '');
CREATE TABLE IF NOT EXISTS profiles(owner TEXT PRIMARY KEY,name_cipher TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS group_meta(room_id INTEGER PRIMARY KEY,title_cipher TEXT NOT NULL,creator TEXT NOT NULL,client_key TEXT NOT NULL,payload_hash TEXT NOT NULL,UNIQUE(creator,client_key));
CREATE TABLE IF NOT EXISTS room_preferences(room_id INTEGER NOT NULL,owner TEXT NOT NULL,space TEXT NOT NULL DEFAULT 'daily',joined_after INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(room_id,owner));
CREATE TABLE IF NOT EXISTS room_cleanup(room_id INTEGER NOT NULL,owner TEXT NOT NULL,cleared_through INTEGER NOT NULL DEFAULT 0,hidden INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(room_id,owner));
CREATE TABLE IF NOT EXISTS community_seats(owner TEXT PRIMARY KEY,number INTEGER NOT NULL UNIQUE CHECK(typeof(number)='integer'AND number>=10000 AND number<=999999999999),assigned INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS contact_aliases(owner TEXT NOT NULL,peer TEXT NOT NULL,name_cipher TEXT NOT NULL,PRIMARY KEY(owner,peer));
"""


class Failure(Exception):
    def __init__(self, words, status=400):
        self.words = words
        self.status = status
        super().__init__(words)


def text(value, limit, required=True):
    if (
        not isinstance(value, str)
        or len(value) > limit
        or "\x00" in value
        or (required and not value.strip())
    ):
        raise Failure("请检查填写内容")
    return value.strip()


class ForumCore:
    def __init__(self, folder):
        root = Path(folder)
        root.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.db_path = root / "forum.sqlite3"
        key = root / "forum.key"
        if not key.exists():
            if self.db_path.exists():
                raise RuntimeError("本地密钥缺失，请从同一份备份恢复")
            with key.open("xb") as f:
                f.write(Fernet.generate_key())
        self.key = key.read_bytes()
        self.cipher = Fernet(self.key)
        with self.connection() as c:
            c.execute("PRAGMA journal_mode=WAL")
            c.executescript(SCHEMA)

    @contextlib.contextmanager
    def connection(self):
        con = sqlite3.connect(self.db_path, timeout=5)
        con.row_factory = sqlite3.Row
        try:
            yield con
            con.commit()
        finally:
            con.close()

    def digest(self, value):
        return hmac.new(self.key, value.encode(), hashlib.sha256).hexdigest()

    def seal(self, purpose, value):
        return self.cipher.encrypt(
            json.dumps({"purpose": purpose, "value": value}, ensure_ascii=False).encode()
        ).decode()

    def unseal(self, purpose, cipher):
        obj = json.loads(self.cipher.decrypt(cipher.encode()))
        if obj["purpose"] != purpose:
            raise Failure("暂时无法读取内容", 500)
        return obj["value"]

    def _room_with(self, con, owner, peer):
        if owner == peer:
            raise Failure("请输入其他人的聊天号")
        self.check_pair(con, owner, peer)
        pair = self.digest("pair:" + ":".join(sorted([owner, peer])))
        now = int(time.time())
        existing = con.execute("SELECT id FROM rooms WHERE pair_hash=?", (pair,)).fetchone()
        if existing:
            con.execute(
                "UPDATE room_cleanup SET hidden=0 WHERE room_id=?AND owner=?", (existing["id"], owner)
            )
            return existing["id"]
        for person in (owner, peer):
            if (
                con.execute(
                    "SELECT count(*)FROM members WHERE owner=?AND room_id NOT IN(SELECT room_id FROM assistant_rooms)",
                    (person,),
                ).fetchone()[0]
                >= 50
            ):
                raise Failure("内测期间最多保留50个会话", 429)
        rid = con.execute(
            "INSERT INTO rooms(pair_hash,created,updated)VALUES(?,?,?)", (pair, now, now)
        ).lastrowid
        con.execute("INSERT INTO members(room_id,owner)VALUES(?,?)", (rid, owner))
        con.execute("INSERT INTO members(room_id,owner)VALUES(?,?)", (rid, peer))
        return rid

    def member(self, con, owner, rid):
        row = con.execute(
            "SELECT m.*,r.updated,max(coalesce(p.joined_after,0),coalesce(d.cleared_through,0))joined_after FROM members m JOIN rooms r ON r.id=m.room_id LEFT JOIN room_preferences p ON p.room_id=m.room_id AND p.owner=m.owner LEFT JOIN room_cleanup d ON d.room_id=m.room_id AND d.owner=m.owner WHERE m.owner=? AND m.room_id=?",
            (owner, rid),
        ).fetchone()
        if not row:
            raise Failure("未找到这个会话", 404)
        return row

    def is_assistant_room(self, con, rid):
        return con.execute("SELECT owner FROM assistant_rooms WHERE room_id=?", (rid,)).fetchone()

    def ensure_assistant_room(self, owner):
        with self.connection() as con:
            con.execute("BEGIN IMMEDIATE")
            if not con.execute("SELECT 1 FROM people WHERE owner=?", (owner,)).fetchone():
                raise Failure("请先登录", 403)
            row = con.execute("SELECT room_id FROM assistant_rooms WHERE owner=?", (owner,)).fetchone()
            if row:
                return row[0]
            now = int(time.time())
            rid = con.execute(
                "INSERT INTO rooms(pair_hash,created,updated)VALUES(?,?,?)",
                ("assistant:" + self.digest(owner), now, now),
            ).lastrowid
            con.execute("INSERT INTO members(room_id,owner)VALUES(?,?)", (rid, owner))
            con.execute("INSERT INTO assistant_rooms VALUES(?,?)", (owner, rid))
            con.commit()
            return rid

    def allocate_seat(self, c, owner):
        """Called only inside a write transaction on registration or migration.
        Read paths never issue seats. Used numbers stay reserved permanently.
        """
        if not c.execute("SELECT 1 FROM people WHERE owner=?", (owner,)).fetchone():
            return ""
        old = c.execute("SELECT number FROM community_seats WHERE owner=?", (owner,)).fetchone()
        if old:
            return str(old["number"])
        for digits in range(5, 13):
            low, high = 10 ** (digits - 1), 10**digits - 1
            capacity = high - low + 1
            used = c.execute(
                "SELECT count(*) FROM community_seats WHERE number BETWEEN ? AND ?", (low, high)
            ).fetchone()[0]
            if used == capacity:
                continue
            for attempt in range(24):
                number = low + secrets.randbelow(capacity)
                if not c.execute("SELECT 1 FROM community_seats WHERE number=?", (number,)).fetchone():
                    break
            else:
                # Uniform free-rank selection avoids endless random retries near saturation.
                rank = secrets.randbelow(capacity - used)
                previous = low - 1
                number = None
                for row in c.execute(
                    "SELECT number FROM community_seats WHERE number BETWEEN ? AND ? ORDER BY number",
                    (low, high),
                ):
                    gap = row["number"] - previous - 1
                    if rank < gap:
                        number = previous + 1 + rank
                        break
                    rank -= gap
                    previous = row["number"]
                if number is None:
                    number = previous + 1 + rank
            c.execute("INSERT INTO community_seats VALUES(?,?,?)", (owner, number, int(time.time())))
            return str(number)
        raise RuntimeError("Seat namespace exhausted")

    def allocate_class(self, c, rid):
        row = c.execute("SELECT number FROM group_settings WHERE room_id=?", (rid,)).fetchone()
        if row:
            return str(row[0])
        for _ in range(100):
            number = 100000 + secrets.randbelow(900000)
            if not c.execute("SELECT 1 FROM group_settings WHERE number=?", (number,)).fetchone():
                break
        else:
            number = max(
                1000000,
                c.execute("SELECT coalesce(max(number),999999)+1 FROM group_settings").fetchone()[0],
            )
        c.execute("INSERT INTO group_settings(room_id,number)VALUES(?,?)", (rid, number))
        return str(number)

    def class_settings(self, c, rid):
        row = c.execute(
            "SELECT number,capacity,avatar_preset FROM group_settings WHERE room_id=?", (rid,)
        ).fetchone()
        return (
            dict(
                class_number=str(row["number"]),
                capacity=row["capacity"],
                avatar_preset=row["avatar_preset"],
            )
            if row
            else dict(class_number="", capacity=12, avatar_preset="")
        )

    def hide_conversation(self, owner, rid, hidden=True):
        # cleanup.hidden: 0 visible, 1 deleted/cleared, 2 shelved with history retained.

        if type(hidden) is not bool:
            raise Failure("请检查会话选项")
        with self.connection() as c:
            c.execute("BEGIN IMMEDIATE")
            self.member(c, owner, rid)
            if self.is_assistant_room(c, rid):
                raise Failure("橘猫同学的入口保留在会话列表中")
            c.execute(
                "INSERT INTO room_cleanup(room_id,owner,cleared_through,hidden)VALUES(?,?,0,?)ON CONFLICT(room_id,owner)DO UPDATE SET hidden=excluded.hidden",
                (rid, owner, 2 if hidden else 0),
            )
            c.commit()

    def contact_name(self, c, viewer, peer):
        row = c.execute(
            "SELECT name_cipher FROM contact_aliases WHERE owner=?AND peer=?", (viewer, peer)
        ).fetchone()
        return self.unseal("contact:" + viewer + ":" + peer, row[0]) if row else self.name(c, peer)

    def is_group(self, c, rid):
        return c.execute("SELECT *FROM group_meta WHERE room_id=?", (rid,)).fetchone()
