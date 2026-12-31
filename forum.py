"""I Hate WeChat: independent everyday chat and a shared feed."""
import re, secrets, threading, time
from concurrent.futures import ThreadPoolExecutor
from werkzeug.security import generate_password_hash, check_password_hash
from forum_core import ForumCore, Failure, text
import notifications
from assistant import BOT, prompt, ask, validate, SECRETS, STYLES, DEFAULT_STYLE

EXTRA = """
CREATE TABLE IF NOT EXISTS preferences(owner TEXT PRIMARY KEY, style TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS credentials(owner TEXT PRIMARY KEY, secret TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS connections(owner TEXT PRIMARY KEY, sealed TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS groups_private(room INTEGER PRIMARY KEY,join_hash TEXT UNIQUE NOT NULL,code TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS first_notes(room INTEGER PRIMARY KEY,sender TEXT NOT NULL,ignored INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS note_consents(room INTEGER PRIMARY KEY,recipient TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS blocks(owner TEXT,peer TEXT,PRIMARY KEY(owner,peer));
CREATE TABLE IF NOT EXISTS assistant_jobs(trigger_id INTEGER PRIMARY KEY,room INTEGER,owner TEXT,mode TEXT,status TEXT,answer INTEGER,reason TEXT);
CREATE INDEX IF NOT EXISTS job_room ON assistant_jobs(room, status);
CREATE TABLE IF NOT EXISTS posts(id INTEGER PRIMARY KEY,owner TEXT,body TEXT,created INTEGER,parent INTEGER);
"""


def require(cond, msg="操作暂不可用", code=400):
    if not cond:
        raise Failure(msg, code)


def now():
    return int(time.time())


class Forum(ForumCore):
    def __init__(self, root):
        super().__init__(root)
        with self.connection() as c:
            c.executescript(EXTRA + notifications.SCHEMA)
            c.executescript(
                """
               CREATE INDEX IF NOT EXISTS ix_jobs_answer ON assistant_jobs(answer);
               CREATE INDEX IF NOT EXISTS ix_jobs_pending ON assistant_jobs(owner,status);
               CREATE INDEX IF NOT EXISTS ix_notes_sender ON first_notes(sender);
            """
            )
            c.execute(
                "UPDATE assistant_jobs SET status='failed',reason='服务已重启，请重新提问。' WHERE status='pending'"
            )
        self.pool = ThreadPoolExecutor(4)
        self.condition = threading.Condition()
        self.versions = {}
        self.instance = secrets.token_hex(6)

    def changed(self, *people):
        with self.condition:
            for who in set(people):
                self.versions[who] = self.versions.get(who, 0) + 1
            self.condition.notify_all()

    def revision(self, owner, version):
        def current():
            return self.instance + "-" + str(self.versions.get(owner, 0))

        with self.condition:
            if version == current():
                self.condition.wait_for(lambda: current() != version, timeout=18)
            return current()

    def throttle(self, subject, kind, limit, seconds=60):
        window = now() // seconds
        with self.connection() as c:
            c.execute("BEGIN IMMEDIATE")
            c.execute(
                "INSERT INTO limits VALUES(?,?,?,1) ON CONFLICT(subject,kind) DO UPDATE SET window=excluded.window,count=CASE WHEN limits.window=excluded.window THEN limits.count+1 ELSE 1 END",
                (subject, kind, window),
            )
            require(
                c.execute(
                    "SELECT count FROM limits WHERE subject=? AND kind=?", (subject, kind)
                ).fetchone()[0]
                <= limit,
                "操作频繁，请稍后再试。",
                429,
            )

    def login(self, data, register, limit=None):
        login = text(data.get("login"), 32).lower()
        pwd = text(data.get("password"), 128)
        require(re.fullmatch("[a-z0-9_]{3,32}", login) and len(pwd) >= 10, "请检查账号格式和密码长度。")
        token = secrets.token_urlsafe(32)
        with self.connection() as c:
            if register:
                name = text(data.get("nickname"), 24)
                require(not re.search("助手|管理员|^橘猫同学$", name), "请换一个昵称")
                owner = secrets.token_urlsafe(18)
                password = generate_password_hash(pwd)
                c.execute("BEGIN IMMEDIATE")
                if limit:
                    require(
                        not c.execute("SELECT 1 FROM people LIMIT 1 OFFSET ?", (limit - 1,)).fetchone(),
                        "试用名额已满，请用已注册账号登录。",
                        403,
                    )
                require(
                    not c.execute("SELECT 1 FROM people WHERE address=?", (login,)).fetchone(), "账号已使用。"
                )
                c.execute("INSERT INTO people VALUES(?,?,0,?)", (owner, login, now()))
                c.execute("INSERT INTO credentials VALUES(?,?)", (owner, password))
                c.execute(
                    "INSERT INTO profiles VALUES(?,?)", (owner, self.seal("profile:" + owner, name))
                )
                self.allocate_seat(c, owner)
            else:
                row = c.execute(
                    "SELECT owner,secret FROM credentials JOIN people USING(owner) WHERE address=?",
                    (login,),
                ).fetchone()
                require(row and check_password_hash(row["secret"], pwd), "账号或密码不正确。")
                owner = row["owner"]
            c.execute("DELETE FROM sessions WHERE expires<=?", (now(),))
            c.execute(
                "INSERT INTO sessions VALUES(?,?,?,?)",
                (self.digest(token), owner, now() + 604800, now()),
            )
        self.ensure_assistant_room(owner)
        return {"token": token}

    def auth(self, token):
        with self.connection() as c:
            r = c.execute(
                "SELECT owner FROM sessions WHERE token_hash=? AND expires>?",
                (self.digest(token), now()),
            ).fetchone()
            require(r, "请重新登录", 401)
            return r[0]

    def name(self, c, owner):
        if owner == BOT:
            return "橘猫同学"
        row = c.execute("SELECT name_cipher FROM profiles WHERE owner=?", (owner,)).fetchone()
        return self.unseal("profile:" + owner, row[0])

    def seat(self, c, owner):
        return str(
            c.execute("SELECT number FROM community_seats WHERE owner=?", (owner,)).fetchone()[0]
        )

    def config(self, c, u):
        row = c.execute("SELECT sealed FROM connections WHERE owner=?", (u,)).fetchone()
        return self.unseal("api:" + u, row[0]) if row else None

    def style(self, c, u):
        row = c.execute("SELECT style FROM preferences WHERE owner=?", (u,)).fetchone()
        return row[0] if row and row[0] in STYLES else DEFAULT_STYLE

    def settings(self, u, d):
        self.throttle(u, "settings", 15)
        op = d.get("action")
        with self.connection() as c:
            if op != "get":
                c.execute("BEGIN IMMEDIATE")
            existing = self.config(c, u)
            style = d.get("style", self.style(c, u))
            require(isinstance(style, str) and style in STYLES, "风格不可用。")
            if op == "get":
                return {
                    "enabled": bool(existing),
                    "style": style,
                    "url": existing["url"] if existing else "",
                    "model": existing["model"] if existing else "",
                }
            if op in ("save", "test"):
                if (
                    not d.get("key")
                    and existing
                    and existing["url"] == d.get("url")
                    and existing["model"] == d.get("model")
                ):
                    d = {**d, "key": existing["key"]}
                cfg = validate(d)
                if op == "save":
                    c.execute(
                        "INSERT OR REPLACE INTO connections VALUES(?,?)",
                        (u, self.seal("api:" + u, cfg)),
                    )
            elif op == "clear":
                c.execute("DELETE FROM connections WHERE owner=?", (u,))
            elif op != "style":
                raise Failure("设置操作无效。")
            if op in ("style", "save"):
                c.execute("INSERT OR REPLACE INTO preferences VALUES(?,?)", (u, style))
        if op == "test":
            ask(cfg, "请只回答“连接成功”。", style)
        else:
            self.changed(u)
        return {"ok": True}

    def members(self, c, r):
        return [m[0] for m in c.execute("SELECT owner FROM members WHERE room_id=?", (r,))]

    def check_pair(self, c, u, v):
        require(
            not c.execute(
                "SELECT 1 FROM blocks WHERE (owner=? AND peer=?) OR (owner=? AND peer=?)", (u, v, v, u)
            ).fetchone(),
            "消息未投递。",
            403,
        )

    def kind(self, c, r):
        return (
            "assistant"
            if self.is_assistant_room(c, r)
            else "group"
            if self.is_group(c, r)
            else "direct"
        )

    def peer(self, c, u, r):
        return next(p for p in self.members(c, r) if p != u)

    def add(self, c, r, u, body, key):
        mid = c.execute(
            "INSERT INTO messages VALUES(NULL,?,?,?, ?,?,?)",
            (r, u, self.seal("room:" + str(r), body), now(), key, self.digest(str(r) + ":" + body)),
        ).lastrowid
        c.execute("UPDATE rooms SET updated=? WHERE id=?", (now(), r))
        c.execute("UPDATE room_cleanup SET hidden=0 WHERE room_id=?", (r,))
        if u != BOT:
            notifications.queue(c, r, u, mid)
        return mid

    def lookup(self, u, d):
        self.throttle(u, "lookup", 35)
        code = text(d.get("number"), 15)
        with self.connection() as c:
            p = c.execute("SELECT owner FROM community_seats WHERE number=?", (code,)).fetchone()
            require(p and p[0] != u, "请检查对方的聊天号。")
            self.check_pair(c, u, p[0])
            existing = c.execute(
                "SELECT id FROM rooms WHERE pair_hash=?",
                (self.digest("pair:" + ":".join(sorted([u, p[0]]))),),
            ).fetchone()
            return dict(name=self.name(c, p[0]), room=existing[0] if existing else None)

    def group(self, u, d):
        op = d.get("action")
        self.throttle(u, "group", 20)
        with self.connection() as c:
            c.execute("BEGIN IMMEDIATE")
            if op == "create":
                title = text(d.get("title"), 36)
                code = secrets.token_hex(8)
                r = c.execute(
                    "INSERT INTO rooms(pair_hash,created,updated) VALUES(?,?,?)",
                    ("group:" + secrets.token_hex(16), now(), now()),
                ).lastrowid
                c.execute(
                    "INSERT INTO group_meta VALUES(?,?,?,?,?)",
                    (
                        r,
                        self.seal("group:" + str(r), title),
                        u,
                        code[:4] + secrets.token_hex(12),
                        self.digest(title),
                    ),
                )
                c.execute(
                    "INSERT INTO groups_private VALUES(?,?,?)",
                    (r, self.digest(code), self.seal("group-code:" + str(r), code)),
                )
                self.allocate_class(c, r)
            else:
                require(op in ("preview", "join"))
                code = text(d.get("code"), 32).lower()
                row = c.execute(
                    "SELECT room FROM groups_private WHERE join_hash=?", (self.digest(code),)
                ).fetchone()
                require(row, "群口令无效。")
                r = row[0]
                group = self.is_group(c, r)
                members = self.members(c, r)
                if op == "preview":
                    return {
                        "title": self.unseal("group:" + str(r), group["title_cipher"]),
                        "count": len(members),
                    }
                if u in members:
                    return {"room": r}
                require(len(members) < 12, "群聊已满。")
                for p in members:
                    self.check_pair(c, u, p)
            floor = c.execute(
                "SELECT coalesce(max(id),0) FROM messages WHERE room_id=?", (r,)
            ).fetchone()[0]
            c.execute("INSERT INTO members(room_id,owner)VALUES(?,?)", (r, u))
            c.execute("INSERT INTO room_preferences VALUES(?,?,'daily',?)", (r, u, floor))
            people = self.members(c, r)
        self.changed(*people)
        return dict(room=r, code=code if op == "create" else "")

    def first_note(self, c, u, r):
        # Unanswered notes from older databases also start sealed. The sender
        # always sees their own text and never receives the recipient's choice.
        return c.execute(
            """SELECT f.sender, f.ignored, (f.sender != ? AND a.room IS NULL) AS locked
               FROM first_notes f LEFT JOIN note_consents a ON a.room=f.room AND a.recipient=?
               WHERE f.room=?""",
            (u, u, r),
        ).fetchone()

    def send(self, u, d):
        key = text(d.get("key"), 80)
        require(len(key) >= 12)
        body = text(d.get("body"), 4000)
        require(not SECRETS.search(body), "请勿在聊天中发送凭据或私密路径。")
        self.throttle(u, "send", 60)
        cfg = None
        with self.connection() as c:
            c.execute("BEGIN IMMEDIATE")
            r = d.get("room")
            if r is None:
                number = text(d.get("number"), 15)
                row = c.execute(
                    "SELECT owner FROM community_seats WHERE number=?", (number,)
                ).fetchone()
                require(row and row[0] != u, "请检查聊天号。")
                r = self._room_with(c, u, row[0])
                if not c.execute("SELECT 1 FROM messages WHERE room_id=?", (r,)).fetchone():
                    require(
                        c.execute("SELECT count(*) FROM first_notes WHERE sender=?", (u,)).fetchone()[0]
                        < 12,
                        "未回复的留言较多，请稍后再试。",
                    )
                    c.execute("INSERT INTO first_notes VALUES(?,?,0)", (r, u))
            require(type(r) is int)
            self.member(c, u, r)
            old = c.execute(
                "SELECT id,room_id,payload_hash FROM messages WHERE author=? AND client_key=?", (u, key)
            ).fetchone()
            if old:
                require(old[1] == r and old[2] == self.digest(str(r) + ":" + body), "发送编号冲突。")
                return dict(room=r, mid=old[0])
            kind = self.kind(c, r)
            question = prompt(body, kind == "assistant")
            cfg = self.config(c, u)
            require(not (cfg and cfg["key"] and cfg["key"] in body), "请勿发送 API 密钥。")
            if kind == "direct":
                self.check_pair(c, u, self.peer(c, u, r))
                pending = self.first_note(c, u, r)
                if pending:
                    if pending["sender"] == u:
                        require(
                            not c.execute("SELECT 1 FROM messages WHERE room_id=?", (r,)).fetchone(),
                            "对方回复后才能继续发送。",
                        )
                        require(question is None, "请先发送普通留言，建立会话后再邀请橘猫同学。")
                    else:
                        require(not pending["ignored"], "请先移回来信。", 403)
                        require(not pending["locked"], "请先同意接收这条留言。", 403)
                        c.execute("DELETE FROM note_consents WHERE room=?", (r,))
                        c.execute("DELETE FROM first_notes WHERE room=?", (r,))
            if question:
                require(d.get("configured", False) is bool(cfg), "接口配置刚刚变化，请核对后再发送。")
                require(
                    c.execute(
                        "SELECT count(*) FROM assistant_jobs WHERE owner=? AND status='pending'", (u,)
                    ).fetchone()[0]
                    < 3,
                    "还有提问处理中，请稍候。",
                )
                require(
                    not c.execute(
                        "SELECT 1 FROM assistant_jobs WHERE room=? AND status='pending'", (r,)
                    ).fetchone(),
                    "橘猫同学正在回答上一条提问。",
                )
            mid = self.add(c, r, u, body, key)
            people = self.members(c, r)
            if question:
                style = self.style(c, u)
                mode = "api" if cfg else "local"
                c.execute(
                    "INSERT INTO assistant_jobs VALUES(?,?,?,?,'pending',NULL,NULL)", (mid, r, u, mode)
                )
        self.changed(*people)
        if question:
            self.pool.submit(self.respond, u, r, mid, question, cfg, sorted(people), style)
        return dict(room=r, mid=mid)

    def respond(self, u, r, mid, question, cfg, original, style):
        answer = None
        try:
            with self.connection() as c:
                if self.config(c, u) != cfg or sorted(self.members(c, r)) != original:
                    raise Failure("会话或个人配置已变化，请重新提问。")
                if self.kind(c, r) == "direct":
                    self.check_pair(c, u, self.peer(c, u, r))
            answer = ask(cfg, question, style)
        except Failure as e:
            reason = e.words
        except Exception:
            reason = "橘猫同学暂时不可用。"
        with self.connection() as c:
            c.execute("BEGIN IMMEDIATE")
            people = self.members(c, r)
            if sorted(people) != original or self.config(c, u) != cfg:
                answer = None
                reason = "会话成员或接口设置已变化，回答未发布。"
            if self.kind(c, r) == "direct":
                try:
                    self.check_pair(c, u, self.peer(c, u, r))
                except Failure:
                    answer = None
                    reason = "会话状态已改变。"
            if answer:
                reply = self.add(c, r, BOT, answer, "answer-" + str(mid))
                c.execute(
                    "UPDATE assistant_jobs SET status='done',answer=? WHERE trigger_id=?", (reply, mid)
                )
            else:
                c.execute(
                    "UPDATE assistant_jobs SET status='failed',reason=? WHERE trigger_id=?",
                    (reason, mid),
                )
        self.changed(*people)

    def organize(self, u, d):
        r = d.get("room")
        require(type(r) is int)
        op = d.get("action")
        if op in ("hide", "restore"):
            self.hide_conversation(u, r, op == "hide")
        else:
            with self.connection() as c:
                c.execute("BEGIN IMMEDIATE")
                self.member(c, u, r)
                require(self.kind(c, r) == "direct")
                peer = self.peer(c, u, r)
                if op == "receive":
                    self.check_pair(c, u, peer)
                    pending = self.first_note(c, u, r)
                    require(
                        pending and pending["sender"] == peer and not pending["ignored"],
                        "这条留言暂时无法接收。",
                        403,
                    )
                    c.execute("INSERT OR IGNORE INTO note_consents VALUES(?,?)", (r, u))
                elif op in ("ignore", "recover"):
                    require(
                        c.execute(
                            "UPDATE first_notes SET ignored=? WHERE room=? AND sender=?",
                            (int(op == "ignore"), r, peer),
                        ).rowcount
                    )
                elif op == "rename":
                    note = text(d.get("note"), 32, False)
                    c.execute("DELETE FROM contact_aliases WHERE owner=? AND peer=?", (u, peer))
                    if note:
                        c.execute(
                            "INSERT INTO contact_aliases VALUES(?,?,?)",
                            (u, peer, self.seal("contact:" + u + ":" + peer, note)),
                        )
                elif op == "block":
                    c.execute("INSERT OR IGNORE INTO blocks VALUES(?,?)", (u, peer))
                elif op == "unblock":
                    c.execute("DELETE FROM blocks WHERE owner=? AND peer=?", (u, peer))
                else:
                    raise Failure("无效操作。")
        self.changed(u)
        return {"ok": True}

    def snapshot(self, u, r):
        with self.connection() as c:
            c.execute("BEGIN")
            if r:
                self.member(c, u, r)
            rooms = []
            for item in c.execute("SELECT room_id FROM members WHERE owner=?", (u,)):
                n = item[0]
                m = self.member(c, u, n)
                kind = self.kind(c, n)
                count = len(self.members(c, n))
                pending = self.first_note(c, u, n) if kind == "direct" else None
                locked = bool(pending and pending["locked"])
                hidden = c.execute(
                    "SELECT hidden FROM room_cleanup WHERE owner=? AND room_id=?", (u, n)
                ).fetchone()
                box = "hidden" if hidden and hidden[0] else kind
                waiting = False
                if kind == "assistant":
                    title = "橘猫同学"
                elif kind == "group":
                    title = self.unseal("group:" + str(n), self.is_group(c, n)["title_cipher"])
                else:
                    peer = self.peer(c, u, n)
                    title = self.contact_name(c, u, peer)
                    if pending:
                        waiting = pending["sender"] == u
                        if not waiting:
                            box = "ignored" if pending["ignored"] else "request"
                    if c.execute("SELECT 1 FROM blocks WHERE owner=? AND peer=?", (u, peer)).fetchone():
                        box = "blocked"
                fields = "id,author,created" if locked else "id,author,created,body_cipher"
                last = c.execute(
                    f"SELECT {fields} FROM messages WHERE room_id=? AND id>? ORDER BY id DESC LIMIT 1",
                    (n, m["joined_after"]),
                ).fetchone()
                info = dict(
                    id=n,
                    title=title,
                    kind=kind,
                    box=box,
                    waiting=waiting,
                    needs_consent=locked,
                    count=count,
                    last_id=last["id"] if last else 0,
                    last_mine=bool(last and last["author"] == u),
                    preview=self.unseal("room:" + str(n), last["body_cipher"])[:55]
                    if last and not locked else "",
                    at=last["created"] if last else 0,
                )
                if n == r and kind == "group":
                    info["members"] = [self.name(c, p) for p in self.members(c, n)]
                    if self.is_group(c, n)["creator"] == u:
                        code = c.execute(
                            "SELECT code FROM groups_private WHERE room=?", (n,)
                        ).fetchone()
                        info["code"] = self.unseal("group-code:" + str(n), code[0])
                rooms.append(info)
            page = self.history_page(c, u, r, 2**63 - 1) if r else dict(messages=[], older=False)
            return dict(
                me={"name": self.name(c, u), "number": self.seat(c, u)},
                configured=bool(self.config(c, u)),
                style=self.style(c, u),
                rooms=sorted(rooms, key=lambda a: -a["at"]),
                **page,
            )

    def history(self, u, d):
        r, before = d.get("room"), d.get("before")
        require(type(r) is int and r > 0 and type(before) is int and 0 < before < 2**63)
        with self.connection() as c:
            c.execute("BEGIN")
            return self.history_page(c, u, r, before)

    def history_page(self, c, u, r, before):
        member = self.member(c, u, r)
        pending = self.first_note(c, u, r)
        if pending and pending["locked"]:
            return dict(messages=[], older=False)
        rows = []
        for row in c.execute(
            """SELECT m.*,j.mode,t.status,t.reason,t.owner AS asker
         FROM messages m LEFT JOIN assistant_jobs j ON j.answer=m.id
         LEFT JOIN assistant_jobs t ON t.trigger_id=m.id
         WHERE m.room_id=? AND m.id>? AND m.id<? ORDER BY m.id DESC LIMIT 101""",
            (r, member["joined_after"], before),
        ):
            if len(rows) == 100:
                return dict(messages=rows[::-1], older=True)
            rows.append(
                dict(
                    id=row["id"],
                    mine=row["author"] == u,
                    name=self.name(c, row["author"]),
                    ai=row["author"] == BOT,
                    mode=row["mode"],
                    at=row["created"],
                    status=row["status"],
                    error=row["reason"] if row["asker"] == u else None,
                    body=self.unseal("room:" + str(r), row["body_cipher"]),
                )
            )
        return dict(messages=rows[::-1], older=False)

    def forum(self, u, d):
        if "body" in d:
            self.throttle(u, "post", 20)
            body = text(d["body"], 2400)
            require(not SECRETS.search(body), "请勿发布凭据。")
            parent = d.get("parent")
            with self.connection() as c:
                if parent is not None:
                    require(
                        type(parent) is int
                        and c.execute(
                            "SELECT 1 FROM posts WHERE id=? AND parent IS NULL", (parent,)
                        ).fetchone()
                    )
                cfg = self.config(c, u)
                require(not (cfg and cfg["key"] and cfg["key"] in body), "请勿发布凭据。")
                c.execute(
                    "INSERT INTO posts VALUES(NULL,?,?,?,?)",
                    (u, self.seal("post", body), now(), parent),
                )
        with self.connection() as c:
            posts = c.execute("SELECT * FROM posts ORDER BY id DESC LIMIT 200").fetchall()
            return {
                "posts": [
                    dict(
                        id=p[0],
                        mine=p[1] == u,
                        name=self.name(c, p[1]),
                        number=self.seat(c, p[1]),
                        body=self.unseal("post", p[2]),
                        at=p[3],
                        parent=p[4],
                    )
                    for p in posts
                ]
            }
