#!/usr/bin/env python3
"""EXAM-146 云电脑网关：给平板一个能真正调用的 /v1 接口。

作用：
  1. 对外只暴露 127.0.0.1:8766，由隧道转发出去；
  2. 必须带令牌（X-Exam-Token 头 或 ?token= 参数）；
  3. 把请求转给本机 Ollama 的 /v1/chat/completions，支持流式输出；
  4. 带 CORS，浏览器 / APK 直接 fetch 不会被打回。

用法：
    python3 gateway.py            # 前台运行
    python3 gateway.py --port 8766
"""
import argparse
import json
import os
import secrets
import sys
import time
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse, parse_qs

OLLAMA = "http://127.0.0.1:11434"
HERE = os.path.dirname(os.path.abspath(__file__))
TOKEN_FILE = os.path.join(HERE, "gateway_token.txt")
MAX_BODY = 128 * 1024
MAX_TOKENS = 800
DEFAULT_MODEL = "qwen2.5:1.5b"


def load_token(rotate: bool = False) -> str:
    if not rotate and os.path.exists(TOKEN_FILE):
        t = open(TOKEN_FILE).read().strip()
        if t:
            return t
    t = secrets.token_urlsafe(18)
    with open(TOKEN_FILE, "w") as f:
        f.write(t)
    os.chmod(TOKEN_FILE, 0o600)
    return t


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    token = ""

    def log_message(self, fmt, *args):
        sys.stderr.write("%s  %s\n" % (time.strftime("%H:%M:%S"), fmt % args))

    # ---------- 通用 ----------
    def _cors(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Headers", "Content-Type, X-Exam-Token, Authorization")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Max-Age", "86400")

    def _json(self, code: int, obj: dict):
        raw = json.dumps(obj, ensure_ascii=False).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(raw)))
        self._cors()
        self.end_headers()
        self.wfile.write(raw)

    def _authed(self, query) -> bool:
        h = self.headers.get("X-Exam-Token") or ""
        if not h:
            auth = self.headers.get("Authorization") or ""
            if auth.lower().startswith("bearer "):
                h = auth[7:].strip()
        if not h:
            h = (query.get("token") or [""])[0]
        return secrets.compare_digest(h, self.token)

    # ---------- 路由 ----------
    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
        self.send_header("Content-Length", "0")
        self.end_headers()

    def do_GET(self):
        u = urlparse(self.path)
        q = parse_qs(u.query)
        if u.path in ("/", "/health"):
            if not self._authed(q):
                return self._json(401, {"error": "bad token"})
            try:
                with urllib.request.urlopen(OLLAMA + "/api/tags", timeout=5) as r:
                    tags = json.load(r)
                models = [m["name"] for m in tags.get("models", [])]
            except Exception as e:
                models = ["(ollama 未就绪: %s)" % e]
            return self._json(200, {"ok": True, "models": models, "engine": "ollama"})
        if u.path == "/v1/models":
            if not self._authed(q):
                return self._json(401, {"error": "bad token"})
            return self._json(200, {"object": "list",
                                    "data": [{"id": DEFAULT_MODEL, "object": "model"}]})
        self._json(404, {"error": "not found"})

    def do_POST(self):
        u = urlparse(self.path)
        q = parse_qs(u.query)
        if u.path not in ("/v1/chat/completions", "/v1/completions"):
            return self._json(404, {"error": "not found"})
        if not self._authed(q):
            return self._json(401, {"error": "bad token"})

        length = int(self.headers.get("Content-Length") or 0)
        if length <= 0 or length > MAX_BODY:
            return self._json(413, {"error": "body too large or empty"})
        try:
            body = json.loads(self.rfile.read(length))
        except Exception:
            return self._json(400, {"error": "invalid json"})

        body.setdefault("model", DEFAULT_MODEL)
        if body.get("max_tokens"):
            body["max_tokens"] = min(int(body["max_tokens"]), MAX_TOKENS)
        stream = bool(body.get("stream"))

        req = urllib.request.Request(
            OLLAMA + "/v1/chat/completions",
            data=json.dumps(body).encode(),
            headers={"Content-Type": "application/json"},
        )
        try:
            resp = urllib.request.urlopen(req, timeout=300)
        except urllib.error.HTTPError as e:
            return self._json(e.code, {"error": e.read().decode("utf-8", "ignore")[:500]})
        except Exception as e:
            return self._json(502, {"error": "upstream: %s" % e})

        if not stream:
            data = resp.read()
            self.send_response(200)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self._cors()
            self.end_headers()
            self.wfile.write(data)
            return

        # 流式：原样把 SSE 分块转给前端
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream; charset=utf-8")
        self.send_header("Cache-Control", "no-cache")
        self.send_header("X-Accel-Buffering", "no")
        self.send_header("Transfer-Encoding", "chunked")
        self._cors()
        self.end_headers()
        try:
            while True:
                line = resp.readline()
                if not line:
                    break
                self.wfile.write(b"%X\r\n%s\r\n" % (len(line), line))
                self.wfile.flush()
            self.wfile.write(b"0\r\n\r\n")
            self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            pass
        finally:
            resp.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=8766)
    ap.add_argument("--rotate", action="store_true")
    a = ap.parse_args()
    Handler.token = load_token(a.rotate)
    srv = ThreadingHTTPServer(("127.0.0.1", a.port), Handler)
    print("网关已启动  http://127.0.0.1:%d" % a.port)
    print("令牌        %s" % Handler.token)
    sys.stdout.flush()
    srv.serve_forever()


if __name__ == "__main__":
    main()