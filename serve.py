"""One process per instance. Bind only to loopback behind a trusted TLS proxy."""
import os
import logging
from pathlib import Path
from waitress import serve
from app import create

if __name__ == "__main__":
    os.umask(0o077)
    logging.getLogger("waitress").setLevel(logging.ERROR)
    origin = os.environ["IHW_ORIGIN"]
    instance = create(
        Path(os.environ["IHW_DATA"]),
        origin=origin,
        signup_code=os.environ["IHW_REGISTRATION_CODE"],
        prefix=os.getenv("IHW_PREFIX", "/"),
        contact=os.environ.get("IHW_PUSH_CONTACT"),
        account_limit=int(os.environ.get("IHW_MAX_USERS", "10")),
    )
    serve(
        instance,
        host="127.0.0.1",
        port=int(os.getenv("PORT", "8791")),
        threads=16,
        connection_limit=64,
        max_request_body_size=64000,
        channel_timeout=60,
        trusted_proxy="127.0.0.1",
        trusted_proxy_count=1,
        trusted_proxy_headers={"x-forwarded-for", "x-forwarded-proto"},
    )
