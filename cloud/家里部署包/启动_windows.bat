@echo off
chcp 65001 >nul
title EXAM-146 云端引擎启动器
cd /d "%~dp0"

echo ============================================
echo   EXAM-146 云端引擎（Ollama + 网关 + 隧道）
echo ============================================
echo.

REM ---------- 1. 检查 Ollama ----------
where ollama >nul 2>nul
if errorlevel 1 (
  echo [!] 没检测到 ollama。
  echo     先去 https://ollama.com/download 装 Windows 版，装完重开这个窗口。
  pause
  exit /b 1
)

REM ---------- 2. 起 Ollama ----------
curl -s -m 3 http://127.0.0.1:11434/api/version >nul 2>nul
if errorlevel 1 (
  echo [1/3] 启动 Ollama ...
  set OLLAMA_HOST=127.0.0.1:11434
  set OLLAMA_ORIGINS=*
  set OLLAMA_KEEP_ALIVE=60m
  start "Ollama" /min cmd /c "set OLLAMA_HOST=127.0.0.1:11434&& set OLLAMA_ORIGINS=*&& set OLLAMA_KEEP_ALIVE=60m&& ollama serve"
  timeout /t 6 /nobreak >nul
) else (
  echo [1/3] Ollama 已在运行
)

curl -s -m 5 http://127.0.0.1:11434/api/version >nul 2>nul
if errorlevel 1 (
  echo [!] Ollama 没起来，手动开个窗口跑 ollama serve 看看报什么错。
  pause
  exit /b 1
)
echo      模型列表：
ollama list

REM ---------- 3. 起令牌网关 ----------
where python >nul 2>nul
if errorlevel 1 (
  echo [!] 没检测到 python，去 python.org 装一个，勾选 Add to PATH。
  pause
  exit /b 1
)
echo [2/3] 启动网关 8766 ...
start "EXAM146 Gateway" /min cmd /c "python gateway.py"

REM ---------- 4. 起隧道 ----------
if not exist cloudflared.exe (
  echo [!] 缺 cloudflared.exe
  echo     去 https://github.com/cloudflare/cloudflared/releases/latest 下
  echo     cloudflared-windows-amd64.exe，改名 cloudflared.exe 放到本目录。
  pause
  exit /b 1
)
echo [3/3] 开公网隧道，等它打印地址 ...
echo.
echo 下面出现的 https://xxxx.trycloudflare.com 就是 App 里要填的服务地址
echo 同目录的 gateway_token.txt 里是令牌，一起填进 App 的「云端引擎」
echo --------------------------------------------
cloudflared.exe tunnel --url http://127.0.0.1:8766

pause