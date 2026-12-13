#!/usr/bin/env python3
"""云电脑本地模型客户端：把一个问题发给本机 Ollama，打印回答和速度。

用法：
    python3 chat.py "你的问题"
    echo "你的问题" | python3 chat.py
"""
import json
import sys
import time
import urllib.request

API = "http://127.0.0.1:11434/v1/chat/completions"
MODEL = "qwen2.5:1.5b"


def ask(text: str, model: str = MODEL, max_tokens: int = 400) -> str:
    body = json.dumps(
        {
            "model": model,
            "messages": [{"role": "user", "content": text}],
            "max_tokens": max_tokens,
            "temperature": 0.6,
        }
    ).encode()
    req = urllib.request.Request(API, data=body, headers={"Content-Type": "application/json"})
    t0 = time.time()
    with urllib.request.urlopen(req, timeout=300) as r:
        data = json.load(r)
    dt = time.time() - t0
    usage = data.get("usage", {})
    n = usage.get("completion_tokens", 0)
    speed = n / dt if dt else 0
    print(data["choices"][0]["message"]["content"].strip())
    print(f"\n--- {model} · 生成 {n} tokens / {dt:.2f}s = {speed:.1f} tok/s")


if __name__ == "__main__":
    q = " ".join(sys.argv[1:]).strip() or sys.stdin.read().strip()
    if not q:
        sys.exit("用法: python3 chat.py \"问题\"")
    ask(q)