#!/usr/bin/env bash
# 生成未签名 HarmonyOS NEXT .hap（需要 DevEco Studio / HarmonyOS SDK 与 hvigorw）。
set -euo pipefail
cd "$(dirname "$0")/.."

VER="2.1.0"
DIST="dist"
OUT="${DIST}/TermuxAIHarness-${VER}-harmonyos-unsigned.hap"

HVIGORW="${HVIGORW:-}"
if [ -z "$HVIGORW" ]; then
  if [ -x "./hvigorw" ]; then
    HVIGORW="./hvigorw"
  elif command -v hvigorw >/dev/null 2>&1; then
    HVIGORW="$(command -v hvigorw)"
  else
    echo "未找到 hvigorw：请安装 DevEco Studio 命令行工具并设置 HVIGORW=/path/to/hvigorw" >&2
    exit 1
  fi
fi

mkdir -p "$DIST"
"$HVIGORW" assembleHap --mode module -p product=default -p buildMode=release --no-daemon

HAP="$(find entry/build -type f -name '*.hap' 2>/dev/null | sort | grep -E 'unsigned|default' | head -n 1 || true)"
if [ -z "$HAP" ]; then
  HAP="$(find entry/build -type f -name '*.hap' 2>/dev/null | sort | head -n 1 || true)"
fi
if [ -z "$HAP" ]; then
  echo "未找到构建出的 .hap，请检查 DevEco / hvigor 输出目录" >&2
  exit 1
fi

cp "$HAP" "$OUT"
echo "未签名 HAP 已生成: ${OUT}"
echo "说明: 此包未签名，需用 DevEco Studio 自动签名或 hap-sign-tool 手动签名后安装。"