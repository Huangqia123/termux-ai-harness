#!/usr/bin/env bash
# 构建 Termux AI Harness Android APK（无 Gradle，aapt2 + javac + d8 + apksigner）
set -e
cd "$(dirname "$0")"

VER_CODE=1070600
VER_NAME=1.7.6
OUT=TermuxAIHarness-${VER_NAME}-android.apk

SDK=$HOME/android-sdk
BT=$SDK/build-tools/34.0.0
AJ=$SDK/platforms/android-34/android.jar
CP="libs/api-13.1.5/classes.jar:libs/aidl-13.1.5/classes.jar:libs/provider-13.1.5/classes.jar"

rm -rf build_out/base.apk build_out/gen build_out/res.zip build_out/classes2 build_out/dex build_out/zip
mkdir -p build_out/gen build_out/classes2 build_out/dex build_out/zip build_out/aidlgen

$BT/aidl -I aidl -o build_out/aidlgen aidl/io/github/huangqia123/termuxaiharness/IRemoteShell.aidl
$BT/aapt2 compile --dir res -o build_out/res.zip
$BT/aapt2 link -o build_out/base.apk -I "$AJ" --manifest AndroidManifest.xml -A assets \
  --java build_out/gen --min-sdk-version 24 --target-sdk-version 34 build_out/res.zip
/home/user/jdk11/bin/javac -source 1.8 -target 1.8 -nowarn -bootclasspath "$AJ" -classpath "$CP" \
  -d build_out/classes2 $(find java build_out/gen build_out/aidlgen -name '*.java')
$BT/d8 --lib "$AJ" --min-api 24 --output build_out/dex \
  $(find build_out/classes2 -name '*.class') \
  libs/api-13.1.5/classes.jar libs/aidl-13.1.5/classes.jar libs/provider-13.1.5/classes.jar

cp build_out/base.apk build_out/zip/base.apk
python3 - "$OUT" <<'PY'
import zipfile, shutil, glob, os
src='build_out/zip/base.apk'; tmp='build_out/zip/base2.apk'
natives=['assets/engine/llama-server']
for f in sorted(glob.glob('native_so/*.so')):
    natives.append((f, 'lib/arm64-v8a/' + os.path.basename(f)))
with zipfile.ZipFile(src) as zin, zipfile.ZipFile(tmp,'w',zipfile.ZIP_DEFLATED) as zout:
    for it in zin.infolist():
        zout.writestr(it, zin.read(it.filename))
    zout.write('build_out/dex/classes.dex','classes.dex',compress_type=zipfile.ZIP_DEFLATED)
    zout.write('assets/engine/llama-server','lib/arm64-v8a/libllama-server-bin.so',compress_type=zipfile.ZIP_DEFLATED)
    for f in sorted(glob.glob('native_so/*.so')):
        zout.write(f, 'lib/arm64-v8a/' + os.path.basename(f), compress_type=zipfile.ZIP_DEFLATED)
shutil.move(tmp, src)
print('entries ok')
PY

$BT/zipalign -f -p 4 build_out/zip/base.apk build_out/aligned.apk
$BT/apksigner sign --ks signing/termux-ai-harness.keystore --ks-pass pass:android --key-pass pass:android \
  --out "$OUT" build_out/aligned.apk
$BT/apksigner verify "$OUT"
ls -la "$OUT"
unzip -l "$OUT" | grep -E "lib/arm64-v8a" 