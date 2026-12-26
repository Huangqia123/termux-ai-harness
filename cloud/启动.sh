#!/usr/bin/env bash
# EXAM-146 云电脑一键启动：Ollama + 令牌网关 + 公网隧道
# 会话/环境重置后重新跑一遍，会自动打印新的接口地址和令牌。
set -u
BASE=/home/user/cloudpc
GW="${GW_DIR:-$(cd "$(dirname "$0")" && pwd)}"
TOKF="$GW/gateway_token.txt"

log(){ printf '[%s] %s\n' "$(date +%H:%M:%S)" "$*"; }

# ---------- 1. Ollama ----------
if curl -s -m 3 http://127.0.0.1:11434/api/version >/dev/null 2>&1; then
  log "Ollama 已在跑：$(curl -s http://127.0.0.1:11434/api/version)"
else
  log "启动 Ollama …"
  setsid env OLLAMA_HOST=127.0.0.1:11434 \
        OLLAMA_MODELS=$BASE/models \
        OLLAMA_KEEP_ALIVE=60m \
        OLLAMA_ORIGINS='*' \
        LD_LIBRARY_PATH=$BASE/root/lib/ollama \
        "$BASE/root/bin/ollama" serve > "$BASE/serve.log" 2>&1 < /dev/null &
  for i in $(seq 1 25); do
    sleep 1
    curl -s -m 2 http://127.0.0.1:11434/api/version >/dev/null 2>&1 && break
  done
  curl -s -m 3 http://127.0.0.1:11434/api/version >/dev/null 2>&1 \
    && log "Ollama 就绪" || { log "Ollama 启动失败，看 $BASE/serve.log"; exit 1; }
fi

# ---------- 2. 令牌网关 ----------
if ss -ltn 2>/dev/null | grep -q ':8766'; then
  log "网关已在跑 (8766)"
else
  log "启动网关 8766 …"
  GW_BIN="${TAIH_GATEWAY_BIN:-}"
  if [ -z "$GW_BIN" ]; then
    for cand in "$GW/taih-gateway" "$(dirname "$0")/../target/release/taih-gateway" "/home/user/Doubao/chats/117467409666050/termux-ai-harness/target/release/taih-gateway"; do
      [ -x "$cand" ] && { GW_BIN="$cand"; break; }
    done
  fi
  if [ -n "$GW_BIN" ] && [ -x "$GW_BIN" ]; then
    log "gateway engine: Rust ($GW_BIN)"
    setsid "$GW_BIN" --port 8766 --token-file "$TOKF" > "$GW/gateway.log" 2>&1 < /dev/null &
  else
    log "gateway engine: Python fallback"
    setsid python3 "$GW/gateway.py" > "$GW/gateway.log" 2>&1 < /dev/null &
  fi
  for i in $(seq 1 15); do sleep 1; ss -ltn 2>/dev/null | grep -q ':8766' && break; done
fi
TOKEN=$(cat "$TOKF" 2>/dev/null || echo "")

# ---------- 3. 公网隧道 ----------
URL=$(grep -oE "https://[a-z0-9-]+\.trycloudflare\.com" "$BASE/tunnel.log" 2>/dev/null | tail -1)
if [ -n "$URL" ] && curl -s --noproxy '*' -m 8 "$URL/health" -H "X-Exam-Token: $TOKEN" 2>/dev/null | grep -q '"ok"'; then
  log "隧道仍有效：$URL"
else
  log "开新隧道 …"
  pkill -f "cloudflared tunnel" >/dev/null 2>&1
  : > "$BASE/tunnel.log"
  setsid "$BASE/cloudflared" tunnel --url http://127.0.0.1:8766 --no-autoupdate \
        > "$BASE/tunnel.log" 2>&1 < /dev/null &
  URL=""
  for i in $(seq 1 30); do
    sleep 2
    URL=$(grep -oE "https://[a-z0-9-]+\.trycloudflare\.com" "$BASE/tunnel.log" 2>/dev/null | tail -1)
    [ -n "$URL" ] && break
  done
fi

# ---------- 4. 自检 ----------
echo
if [ -n "${URL:-}" ]; then
  H=$(curl -s --noproxy '*' -m 10 "$URL/health" -H "X-Exam-Token: $TOKEN")
  echo "$H" | grep -q '"ok"' && log "公网自检通过" || log "公网自检异常：$H"
  cat > "$GW/接口信息.txt" <<EOF
BASE URL : $URL
TOKEN    : $TOKEN
模型     : qwen2.5:1.5b
健康检查 : curl "$URL/health" -H "X-Exam-Token: $TOKEN"
对话接口 : POST $URL/v1/chat/completions
生成时间 : $(date '+%Y-%m-%d %H:%M:%S')
EOF
  echo "──────────────────────────────────────────"
  echo " 接口地址  $URL"
  echo " 令牌      $TOKEN"
  echo " 自测页    $GW/AI接口自测.html"
  echo "──────────────────────────────────────────"
else
  log "隧道没起来，看 $BASE/tunnel.log"
  tail -5 "$BASE/tunnel.log"
fi