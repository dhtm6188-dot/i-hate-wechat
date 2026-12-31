#!/bin/zsh
set -eu
cd "${0:A:h}"
export PATH="/Library/Frameworks/Python.framework/Versions/3.10/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
py=python3
if [[ -x .venv/bin/python ]]; then py=.venv/bin/python; fi
if ! "$py" -c 'import flask, cryptography' 2>/dev/null; then
  echo '首次运行，安装独立环境和依赖。'
  python3 -m venv .venv
  py=.venv/bin/python
  "$py" -m pip install -r requirements.txt
fi
export PORT=8791
if /usr/bin/curl -fsS --max-time 2 "http://127.0.0.1:$PORT/" 2>/dev/null | grep -q 'I Hate WeChat'; then
  /usr/bin/open "http://127.0.0.1:$PORT/"
  exit 0
fi
echo '保持窗口打开，按 Control+C 退出。'
exec "$py" app.py --open
