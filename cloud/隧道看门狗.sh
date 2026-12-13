#!/usr/bin/env bash
# 保持 localhost.run 反向隧道在线：断了自动重开，并把新地址写到 当前地址.txt
set -u
LOG=/home/user/cloudpc/lhr.log
OUT="/home/user/Doubao/chats/117467409666050/云电脑/当前地址.txt"
TOKF="/home/user/Doubao/chats/117467409666050/云电脑/gateway_token.txt"
T=$(cat "$TOKF")

alive() {
  local u; u=$(grep -oE "https://[a-z0-9]+\.app\.lhr\.life" "$LOG" 2>/dev/null | tail -1)
  [ -n "$u" ] || return 1
  curl -s --noproxy '*' -m 8 "$u/health" -H "X-Exam-Token: $T" 2>/dev/null | grep -q '"ok"'
}

FAILS=0
while true; do
  if alive; then
    FAILS=0
  else
    FAILS=$((FAILS+1))
    # 连挂 3 次（约 90 秒）才判定隧道真的死了，避免一次抖动就换地址
    [ "$FAILS" -lt 3 ] || if true; then
    pkill -f "nokey@localhost.run" 2>/dev/null
    : > "$LOG"
    env -u http_proxy -u https_proxy -u HTTP_PROXY -u HTTPS_PROXY \
      setsid ssh -T -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
      -o ServerAliveInterval=30 -o ExitOnForwardFailure=yes \
      -R 80:127.0.0.1:8766 nokey@localhost.run >> "$LOG" 2>&1 < /dev/null &
    for i in $(seq 1 20); do sleep 2; alive && break; done
    U=$(grep -oE "https://[a-z0-9]+\.app\.lhr\.life" "$LOG" | tail -1)
    if [ -n "${U:-}" ]; then
      printf '地址 %s\n令牌 %s\n更新时间 %s\n' "$U" "$T" "$(date '+%F %T')" > "$OUT"
      echo "[$(date +%H:%M:%S)] 新地址 $U" >> /home/user/cloudpc/watchdog.log
    fi
    FAILS=0
    fi
  fi
  sleep 30
done
