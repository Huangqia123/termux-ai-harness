# cloud/ — 云端引擎与公网隧道

平板只做客户端，模型跑在一台性能更好的机器上。这一层由三部分组成：

```
平板 App  ──https──▶  公网隧道  ──▶  taih-gateway (8766)  ──▶  ollama (11434)
```

## 组成

| 文件 | 作用 |
| --- | --- |
| `taih-gateway`（Rust，见 `rust/src/gateway.rs`） | 2.1.0 起的默认令牌网关。强制 `X-Exam-Token`，CORS 全开，SSE 流式转发，body 上限 128KB、`max_tokens` 上限 800；不支持 TLS，公网请走隧道 |
| `gateway.py` | 旧版纯标准库令牌网关，仅作未安装 Rust 二进制时的后备 |
| `启动.sh` | Linux 一键起 Ollama + 网关 + 隧道，优先用 `taih-gateway`，打印当次公网地址和令牌 |
| `隧道看门狗.sh` | 每 30 秒巡检隧道，连续 3 次失败才重开，新地址写入 `当前地址.txt` |

构建 Rust 网关：`cargo build --release --bin taih-gateway`，产物在 `target/release/taih-gateway`；也可用 `install.sh` 安装到 PATH。

## 快速开始（Linux）

```bash
export OLLAMA_MODELS=/path/to/models
bash 启动.sh
```

脚本会打印：

```
接口地址  https://xxxx.trycloudflare.com
令牌      xxxxxxxxxxxxx
```

把这两项填进 App 抽屉里的「云端引擎」区块，点「测试连接」→「保存并切换」。

## 接口

- `GET /health` → `{"ok": true, "models": [...], "engine": "ollama"}`
- `GET /v1/models`
- `POST /v1/chat/completions` — OpenAI 兼容，支持 `stream: true`

所有接口都需要 `X-Exam-Token`（也接受 `Authorization: Bearer` 或 `?token=`）。

## 为什么不直接用商用 API

国内商用大模型 API 基本都要求实名认证，未成年人无法独立开通。本方案用开源模型 + 自建网关，成本只有一台机器。

## 实测数据

云主机 2 核 3.9GB 无 GPU，`qwen2.5:1.5b`（Q4_K_M，986MB，32k 上下文）：

- 生成速度 11.6–11.8 tok/s
- 中文短答首字 3–4 秒
- 7B 模型内存不足，跑不动

## 隧道选型踩坑记录

| 方案 | 结论 |
| --- | --- |
| Cloudflare quick tunnel | 延迟最低、国内可达，但同 IP 建太多会 `429 Tunnelstore request failed`，且匿名隧道随时可能被回收 |
| pinggy (`a.pinggy.io`) | 免费版对**浏览器 UA** 的请求插播一张 HTML 调试页，WebView 里直接报 `Unexpected token '<'`，不可用 |
| localhost.run (`nokey@localhost.run`) | 不插播，预检和真实对话都能过，但免费域名重连即换，会话一断就 502 |

**结论**：免费匿名隧道天生不可靠。要稳定只有三条路——具名隧道 + 自有域名、固定子域名的付费/注册型服务、或者干脆让客户端和服务端待在同一个局域网里直连内网 IP。
