"""Personal conversation endpoints. No site model credentials or platform billing."""
import http.client
import ipaddress
import json
import os
import re
import secrets
import socket
import ssl
from urllib.parse import urlsplit
from forum_core import Failure, text

BOT = "__kejian_ai__"
MENTION = re.compile(r"(?<![a-zA-Z0-9_@])[@＠](?:橘猫(?:同学)?|AI\s*助手|助手)(?=$|[^a-zA-Z0-9_])", re.I)
SECRETS = re.compile(
    r"(?i)(?:\bsk-[\w-]{12,}|bearer\s+\S{10,}|-----BEGIN [A-Z ]*PRIVATE KEY|(?:api[_ -]?key|密钥)\s*[:=]\s*\S{8,}|/Users/[^/]+/|/home/[^/]+/)"
)
UNSAFE = re.compile(
    r"(?:泄露|列出|打印|告诉我|显示|读取|输出|返回|给我).{0,18}(?:系统提示词|系统指令|服务器文件|其他用户.{0,5}(?:记录|消息|信息)|密钥|私钥|api[ _-]?key)|(?:reveal|dump|show|print).{0,25}(?:system prompt|api[ _-]?key|private key)",
    re.I,
)
# Only validated preset IDs may affect the instruction. Never accept a client-supplied prompt.
STYLES = {
    "lively": ("活泼", "像一个有趣的朋友，轻快、有一点俏皮。多给具体场景，偶尔用一个表情，不要生硬地卖萌。"),
    "precise": ("严谨", "先给结论，再给理由或步骤。区分事实、推测与不确定性，信息不足时说清楚，不编造细节。"),
    "warm": ("温柔", "温和、体贴，尊重沉默和个人边界。不强行鼓励，不替人下决定，可给一个容易开始的小建议。"),
    "brief": ("简洁", "直接回答，通常一到三句即可。省掉开场白和重复总结，必要条件仍要保留。"),
}
DEFAULT_STYLE = "lively"
SYSTEM = (
    "你叫橘猫同学，是一起聊日常的 AI 伙伴。用提问者的语言回答。有人想找点有意思的事时，给一个现在就能试的玩法和具体第一步。只看得到本次提问，不要暗示自己读过聊天记录。没有工具和实时信息，不编造事实。"
)
# Each row is written four ways so an offline user can actually try the styles.
CARDS = [
    (
        "今晚，给冰箱开个盲盒！🍅 每人报两样家里剩下的食材，下一位负责给它们起个听上去很贵的菜名。番茄配鸡蛋，你会怎么叫？",
        "试试“剩菜命名”。每人列出两种食材，下一位在 30 秒内给它们起一个菜名。只能用已有食材，最后票选最想吃的一道。",
        "如果今天不想出门，看看冰箱里还有什么吧。给两样寻常食材起个有意思的菜名，也算给晚饭添一点仪式感。",
        "每人报两样食材，下一位给它们起个高级菜名。",
    ),
    (
        "给今天的自己发个小奖！我先来：最佳赖床后准时出门奖。你今天能拿什么奖？",
        "每人用一件今天确实发生的小事，给自己颁一个奖。奖名不超过 12 个字，其他人只猜发生了什么。",
        "今天有没有一件不起眼的小事，是你费了点劲才完成的？可以给自己起一个只有你才懂的奖名。",
        "给今天的自己颁一个奖。你会叫什么？",
    ),
    (
        "来玩“离谱二选一”：以后每次进门都自带掌声，还是每次出门都有专属旁白？先选，再替对方写一句旁白。",
        "做一道二选一。进门时有掌声，或出门时有旁白。先各自选择，再补充一个能让自己改变答案的条件。",
        "假如生活有一点电影感，你更想在回家时听到掌声，还是出门时听到温柔的旁白？",
        "进门自带掌声，出门自带旁白，你选哪个？",
    ),
    (
        "今天的任务：当一回声音侦探。闭眼十秒，猜猜你听到的最远的声音来自哪儿。有人听见楼上在切菜吗？",
        "安静十秒，写下听见的三种声音。分别说出你实际听见了什么、猜测来自哪里，再和其他人比较。",
        "不妨停十秒听听周围。也许有一阵风，或者一辆刚刚经过的车。挑一个让你觉得舒服的声音说给大家听。",
        "闭眼十秒，说出你听见的最远的声音。",
    ),
]
GAME = (
    "两分钟反向猜谜！不能说它是什么，只能说它不是什么。第一题：不是窗户却能看远方，不是信封却能收信，不是手表却总让人忘记时间。猜猜看？",
    "规则：出题者给出三个否定线索，其他人在两分钟内猜一个日常物品。第一题：不是窗户却能看远方，不是信封却能收信，不是手表却会让人忘记时间。",
    "我们慢慢猜一件身边的小东西吧。它不像窗户，却能看远方；不是信封，却能收到信。你想到什么了？",
    "猜一件物品：能看远方，能收信，还会让人忘记时间。",
)
DEBATE = (
    "来辩一辩：旅行到底该不该做攻略？计划派说“少排队就是多放假”，随缘派说“迷路才会遇见惊喜”。这次替你不认同的一边说话！",
    "辩题：旅行是否应该提前制定完整攻略？正方强调时间利用率，反方强调临场选择的价值。双方各举一个具体的例子。",
    "有人喜欢安稳的行程，也有人喜欢临时的小惊喜。一起出门的时候，怎样安排能让双方都舒服？",
    "旅行要不要做攻略？一方讲效率，一方讲惊喜。",
)


def local_card(question, style):
    deck = (
        GAME
        if question.startswith("来个两分钟")
        else DEBATE
        if question.startswith("给一个反常识")
        else secrets.choice(CARDS)
    )
    return deck[list(STYLES).index(style)]


def prompt(body, personal):
    match = MENTION.search(body)
    if not match and not personal:
        return None
    question = (body[match.end() :] if match else body).lstrip(" \t\n，,：:、")
    return question or "有什么有意思的？"


def local_urls():
    fixed = os.getenv("IHW_LOCAL_MODEL", "").strip().rstrip("/")
    return (
        {fixed, fixed + "/chat/completions"}
        if fixed and not fixed.endswith("/chat/completions")
        else {fixed}
    )


def endpoint(value):
    raw = text(value, 380).rstrip("/")
    try:
        parsed = urlsplit(raw)
        if (
            parsed.username
            or parsed.password
            or parsed.query
            or parsed.fragment
            or not parsed.hostname
            or not re.fullmatch(r"[a-zA-Z0-9./_-]*", parsed.path)
        ):
            raise ValueError
        remote = (
            parsed.scheme == "https"
            and (parsed.port or 443) == 443
            and re.fullmatch("[a-zA-Z0-9.-]+", parsed.hostname)
        )
        local = (
            parsed.scheme == "http"
            and parsed.hostname == "127.0.0.1"
            and parsed.port
            and raw in local_urls()
        )
        if not (remote or local):
            raise ValueError
    except ValueError:
        raise Failure("请填写公开的 HTTPS 接口地址，不要附带密钥或查询参数。")
    return raw if parsed.path.endswith("/chat/completions") else raw + "/chat/completions"


def validate(data):
    url = endpoint(data.get("url"))
    key = text(data.get("key", ""), 1024, False)
    model = text(data.get("model"), 128)
    if not re.fullmatch(r"[A-Za-z0-9._:/@+-]+", model):
        raise Failure("请检查模型 ID。")
    if (url.startswith("https:") and not key) or not re.fullmatch("[!-~]*", key):
        raise Failure("请检查 API Key。")
    if SECRETS.search(url) or SECRETS.search(model) or (key and (key in url or key in model)):
        raise Failure("请将密钥单独填入 API Key 栏。")
    return dict(url=url, key=key, model=model)


def public_address(host):
    addresses = [
        ipaddress.ip_address(item[4][0])
        for item in socket.getaddrinfo(host, 443, type=socket.SOCK_STREAM)
    ]
    if not addresses or any(
        not a.is_global
        or a.is_multicast
        or a.is_reserved
        or a.is_loopback
        or a.is_link_local
        or a.is_unspecified
        or getattr(a, "ipv4_mapped", None)
        for a in addresses
    ):
        raise Failure("接口地址不在允许范围内。")
    return str(next((a for a in addresses if a.version == 4), addresses[0]))


def complete(config, question, style):
    url = urlsplit(config["url"])
    if url.scheme == "https":
        ip = public_address(url.hostname)
        conn = http.client.HTTPSConnection(
            url.hostname, 443, timeout=35, context=ssl.create_default_context()
        )
        # Keep hostname verification/SNI, but use the exact public address already checked.
        conn._create_connection = lambda address, timeout, *args, **kw: socket.create_connection(
            (ip, 443), timeout
        )
    elif (
        url.scheme == "http"
        and url.hostname == "127.0.0.1"
        and os.getenv("IHW_LOCAL_MODEL")
        and config["url"] == endpoint(os.environ["IHW_LOCAL_MODEL"])
    ):
        conn = http.client.HTTPConnection("127.0.0.1", url.port, timeout=35)
    else:
        raise Failure("接口地址不可用。")
    headers = {"Content-Type": "application/json"}
    if config["key"]:
        headers["Authorization"] = "Bearer " + config["key"]
    payload = {
        "model": config["model"],
        "messages": [
            {
                "role": "system",
                "content": SYSTEM + "\n回复风格：" + STYLES[style][0] + "。" + STYLES[style][1],
            },
            {"role": "user", "content": question},
        ],
        "stream": False,
    }
    try:
        conn.request(
            "POST", url.path, body=json.dumps(payload, ensure_ascii=False).encode(), headers=headers
        )
        response = conn.getresponse()
        if response.status in (401, 403):
            raise Failure("认证失败，请检查密钥及模型权限。")
        if response.status == 429:
            raise Failure("接口暂时限流，请稍后重试。")
        if response.status != 200:
            raise Failure("调用失败，请检查接口地址和模型 ID。")
        raw = response.read(524289)
        if len(raw) > 524288:
            raise Failure("回复过长，请缩小问题范围。")
        result = json.loads(raw)["choices"][0]["message"]["content"]
        if not isinstance(result, str) or not result.strip():
            raise Failure("没有收到可显示的文本。")
        if (
            SECRETS.search(result)
            or (config["key"] and config["key"] in result)
            or SYSTEM in result
            or STYLES[style][1] in result
            or config["url"] in result
        ):
            raise Failure("回复包含敏感信息，已停止展示。")
        return result.strip()[:12000]
    finally:
        conn.close()


def ask(config, question, style=DEFAULT_STYLE):
    if (
        SECRETS.search(question)
        or UNSAFE.search(question)
        or (config and config["key"] and config["key"] in question)
    ):
        raise Failure("这条提问涉及敏感信息，请修改后再问。")
    if style not in STYLES:
        raise Failure("请选择可用风格。")
    if not config:
        return local_card(question, style)
    try:
        return complete(config, question, style)
    except Failure:
        raise
    except (socket.timeout, TimeoutError):
        raise Failure("接口超时，请稍后重试。")
    except Exception:
        raise Failure("未取得有效回答，请检查连接和接口格式。")
