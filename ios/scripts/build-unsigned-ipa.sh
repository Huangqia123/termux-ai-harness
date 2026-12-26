#!/usr/bin/env bash
# 生成未签名 iOS/iPadOS .ipa（必须在 macOS + Xcode 上运行）。
set -euo pipefail
cd "$(dirname "$0")/.."

VER="2.1.6"
SCHEME="TermuxAIHarness"
PROJECT="TermuxAIHarness.xcodeproj"
BUILD_DIR="build"
ARCHIVE="${BUILD_DIR}/${SCHEME}.xcarchive"
DIST="dist"
IPA="${DIST}/TermuxAIHarness-${VER}-ios-unsigned.ipa"

rm -rf "$ARCHIVE" "${BUILD_DIR}/ipa" "$IPA"
mkdir -p "$DIST" "${BUILD_DIR}/ipa/Payload"

xcodebuild \
  -project "$PROJECT" \
  -scheme "$SCHEME" \
  -configuration Release \
  -sdk iphoneos \
  -archivePath "$ARCHIVE" \
  -destination "generic/platform=iOS" \
  CODE_SIGNING_ALLOWED=NO \
  CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY="" \
  CODE_SIGN_STYLE=Manual \
  archive

APP="${ARCHIVE}/Products/Applications/${SCHEME}.app"
if [ ! -d "$APP" ]; then
  echo "找不到归档产物: $APP" >&2
  exit 1
fi

cp -R "$APP" "${BUILD_DIR}/ipa/Payload/"
(
  cd "${BUILD_DIR}/ipa"
  zip -qry "../../${IPA}" Payload
)

echo "未签名 IPA 已生成: ${IPA}"
echo "说明: 此包未签名，需用 AltStore / Sideloadly / 自签证书工具手动签名后安装。"