#!/usr/bin/env python3
"""把 Termux 的 adb 及其 aarch64 依赖库收拢成一套可塞进 APK 的 so 目录。

做三件事：
1. 从 Termux 官方源按需下载 deb，解出 adb 与依赖的 .so；
2. 递归补齐 DT_NEEDED 闭包（Android 系统自带的那批不下载）；
3. patchelf 把所有 "libx.so.N" 改成 "libxN.so"，并同步改写依赖方的 DT_NEEDED
   —— 因为 Android 打包只认 lib/ 下 *以 .so 结尾* 的文件。
"""
import os
import re
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request
import tarfile
import lzma

BASE = "https://packages.termux.dev/apt/termux-main/"
OUT = "/home/user/cloudpc/adbbundle"
DL = "/home/user/cloudpc/adbdl"

# Android 系统自带的库，不打包
SYSTEM = {
    "libc.so", "libm.so", "libdl.so", "liblog.so", "libandroid.so",
    "libstdc++.so", "libGLESv2.so", "libEGL.so", "libjnigraphics.so",
    "libmediandk.so", "libneuralnetworks.so", "libnativewindow.so",
    "libcamera2ndk.so", "libvulkan.so", "libOpenSLES.so", "libaaudio.so",
}

# 常见 so 名 -> Termux 包名
GUESS = {
    "libprotobuf.so": "libprotobuf",
    "libfmt.so": "fmt",
    "libutf8_validity.so": "libprotobuf",
    "liblz4.so": "liblz4",
    "libzstd.so.1": "zstd",
    "libz.so.1": "zlib",
    "libz.so": "zlib",
    "libbrotlidec.so": "brotli",
    "libbrotlienc.so": "brotli",
    "libbrotlicommon.so": "brotli",
    "libc++_shared.so": "libc++",
}


def pool_urls(pkg):
    p = pkg.replace("+", "%2B")
    for letter in (pkg[0].lower(), pkg[:3].lower(), pkg[:4].lower(), "lib" + pkg[0].lower()):
        yield f"{BASE}pool/main/{letter}/{p}/"


def find_deb(pkg):
    for url in pool_urls(pkg):
        try:
            html = urllib.request.urlopen(url, timeout=20).read().decode("utf-8", "ignore")
        except Exception:
            continue
        cands = re.findall(r'(%s_[^"]*_aarch64\.deb)' % re.escape(pkg.replace("+", "%2B")), html)
        if not cands:
            cands = re.findall(r'([A-Za-z0-9+%_.-]+_aarch64\.deb)', html)
        if cands:
            return url + cands[-1]
    return None


def fetch(pkg):
    os.makedirs(DL, exist_ok=True)
    deb = os.path.join(DL, pkg.replace("/", "_") + ".deb")
    if os.path.exists(deb) and os.path.getsize(deb) > 1000:
        return deb
    u = find_deb(pkg)
    if not u:
        print(f"  [x] 找不到包：{pkg}")
        return None
    try:
        data = urllib.request.urlopen(u, timeout=120).read()
    except Exception as e:
        print(f"  [x] 下载失败 {pkg}: {e}")
        return None
    open(deb, "wb").write(data)
    print(f"  [ok] {pkg}  {len(data)//1024} KB")
    return deb


def extract_libs(deb, need_names):
    """从 deb 里挑出需要的 .so，返回 {soname: path}"""
    got = {}
    tmp = DL + "/x"
    shutil.rmtree(tmp, ignore_errors=True)
    os.makedirs(tmp, exist_ok=True)
    subprocess.run(["ar", "x", deb], cwd=tmp, check=True, capture_output=True)
    data_tar = None
    for f in os.listdir(tmp):
        if f.startswith("data.tar"):
            data_tar = os.path.join(tmp, f)
    if not data_tar:
        return got
    if data_tar.endswith(".zst"):
        import zstandard
        fh = open(data_tar, "rb")
        reader = zstandard.ZstdDecompressor().stream_reader(fh)
        t = tarfile.open(fileobj=reader, mode="r|")
        for m in t:
            if not m.isfile():
                continue
            base = os.path.basename(m.name)
            if base in need_names:
                dst = os.path.join(OUT, base)
                with open(dst, "wb") as fh2:
                    fh2.write(t.extractfile(m).read())
                got[base] = dst
        fh.close()
        return got

    with tarfile.open(data_tar) as t:
        for m in t.getmembers():
            if not m.isfile():
                continue
            base = os.path.basename(m.name)
            if base in need_names:
                f = t.extractfile(m)
                dst = os.path.join(OUT, base)
                with open(dst, "wb") as fh:
                    fh.write(f.read())
                got[base] = dst
    return got


def needed(path):
    try:
        out = subprocess.run(["readelf", "-d", path], capture_output=True, text=True).stdout
    except Exception:
        return []
    return re.findall(r"\(NEEDED\)\s+Shared library: \[([^\]]+)\]", out)


def main():
    os.makedirs(OUT, exist_ok=True)
    # 1. adb 本体
    adb_src = "/tmp/at/ex/data/data/com.termux/files/usr/bin/adb"
    if not os.path.exists(adb_src):
        print("缺 adb 原文件"); sys.exit(1)
    shutil.copy2(adb_src, os.path.join(OUT, "libadb-bin.so"))
    print("[adb] libadb-bin.so")

    # 2. 依赖闭包
    queue = []
    for f in os.listdir(OUT):
        for n in needed(os.path.join(OUT, f)):
            if n not in SYSTEM:
                queue.append(n)
    done = set()
    while queue:
        name = queue.pop(0)
        if name in done:
            continue
        done.add(name)
        if os.path.exists(os.path.join(OUT, name)):
            continue
        pkg = GUESS.get(name)
        if not pkg:
            # libabsl_xxx.so -> abseil-cpp
            pkg = "abseil-cpp" if name.startswith("libabsl") else None
        if not pkg:
            print(f"  [?] 不知道怎么找 {name}，跳过")
            continue
        deb = fetch(pkg)
        if not deb:
            continue
        got = extract_libs(deb, {name})
        if name not in got:
            print(f"  [!] {pkg} 里没有 {name}")
            continue
        for n in needed(got[name]):
            if n not in SYSTEM and n not in done:
                queue.append(n)

    # 3. 改名：libz.so.1 -> libz1.so
    def newname(n):
        m = re.match(r"^(lib.+?)\.so\.(\d+)$", n)
        return f"{m.group(1)}{m.group(2)}.so" if m else n

    files = sorted(f for f in os.listdir(OUT) if f.endswith(".so") or ".so." in f)
    print(f"\n共 {len(files)} 个文件，开始改 soname")
    mapping = {f: newname(f) for f in files}
    # 先改 soname
    for f in files:
        dst = os.path.join(OUT, f)
        sn = newname(f)
        if sn != f:
            subprocess.run(["patchelf", "--set-soname", sn, dst], check=True)
    # 再改依赖引用
    for f in files:
        dst = os.path.join(OUT, f)
        deps = needed(dst)
        for d in deps:
            nd = newname(d)
            if nd != d:
                subprocess.run(["patchelf", "--replace-needed", d, nd, dst], check=True)
    # 最后改名落盘
    for f in files:
        sn = mapping[f]
        if sn != f:
            os.rename(os.path.join(OUT, f), os.path.join(OUT, sn))

    # 4. 自检：所有 NEEDED 都能在目录里或系统里找到
    print("\n=== 自检 ===")
    ok = True
    present = set(os.listdir(OUT))
    for f in sorted(present):
        for d in needed(os.path.join(OUT, f)):
            if d in SYSTEM:
                continue
            if d not in present:
                print(f"  [缺] {f} -> {d}")
                ok = False
    total = sum(os.path.getsize(os.path.join(OUT, f)) for f in present) / 1048576
    print(f"文件 {len(present)} 个，合计 {total:.1f} MB，依赖闭包 {'完整' if ok else '有缺口'}")


if __name__ == "__main__":
    main()