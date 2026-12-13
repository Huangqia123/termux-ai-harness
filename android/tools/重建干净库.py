#!/usr/bin/env python3
"""不碰 ELF 结构，只在 .dynstr 里原地改 DT_NEEDED 字符串，产出干净的 adb 库目录。

为什么不再用 patchelf：它会把动态段搬家、文件涨十几万字节，Android 链接器对这种
重构过的 .so 很敏感。这里改成"只改名字"，文件其余字节一个不动。
"""
import os
import re
import struct
import subprocess
import tarfile
import zstandard

DL = "/home/user/cloudpc/adbdl"
OUT = "/home/user/cloudpc/adbbundle2"
SRC = "/home/user/cloudpc/adbbundle"   # 上一版目录，用来拿"需要哪些文件"的清单

# 名字映射：DT_NEEDED 里的原名 -> 新名（必须更短或等长，且以 .so 结尾）
RENAME = {
    "libc++_shared.so": "libcxx_t.so",
    "libz.so.1": "libz1.so",
    "libzstd.so.1": "libzstd1.so",
}
# 上一版目录里的文件名 -> (在 deb 池里的原名, 新文件名)
TRANS = {
    "libc++_shared_termux.so": ("libc++_shared.so", "libcxx_t.so"),
    "libz1.so": ("libz.so.1", "libz1.so"),
    "libzstd1.so": ("libzstd.so.1", "libzstd1.so"),
}


def parse_dynstr(path):
    """返回 (文件偏移, 大小) of .dynstr，用 readelf 解析，避免手写 ELF 解析。"""
    out = subprocess.run(["readelf", "-S", "-W", path], capture_output=True, text=True).stdout
    for line in out.splitlines():
        if ".dynstr" in line:
            parts = line.split()
            # [Nr] Name Type Address Off Size ...
            try:
                i = parts.index(".dynstr")
            except ValueError:
                continue
            off = int(parts[i + 3], 16)
            size = int(parts[i + 4], 16)
            return off, size
    return None


def patch_needed(path):
    """把 .dynstr 里出现的旧名字原地替换成新名字（只写更短/等长的）。"""
    res = parse_dynstr(path)
    if not res:
        return []
    off, size = res
    with open(path, "r+b") as f:
        f.seek(off)
        blob = bytearray(f.read(size))
        changed = []
        for old, new in RENAME.items():
            if len(new) > len(old):
                raise SystemExit(f"{new} 比 {old} 长，不能在原地改")
            needle = old.encode() + b"\0"
            idx = 0
            while True:
                i = blob.find(needle, idx)
                if i < 0:
                    break
                pad = len(needle) - len(new.encode()) - 1
                blob[i:i + len(needle)] = new.encode() + b"\0" * (pad + 1)
                changed.append((old, new))
                idx = i + len(new) + 1
        if changed:
            f.seek(off)
            f.write(blob)
    return changed


def extract_all():
    """把所有 deb 里的 .so 原样解到一个池子里（软链按目标内容落地）。"""
    os.makedirs(OUT, exist_ok=True)
    pool = {}
    for deb in sorted(os.listdir(DL)):
        if not deb.endswith(".deb"):
            continue
        d = os.path.join("/tmp/ex", deb)
        os.makedirs(d, exist_ok=True)
        subprocess.run(["ar", "x", os.path.join(DL, deb)], cwd=d, check=True, capture_output=True)
        dt = [f for f in os.listdir(d) if f.startswith("data.tar")][0]
        p = os.path.join(d, dt)
        if p.endswith(".zst"):
            fh = open(p, "rb")
            reader = zstandard.ZstdDecompressor().stream_reader(fh)
            tf = tarfile.open(fileobj=reader, mode="r|")
            members = []
            for m in tf:
                members.append((m, tf.extractfile(m).read() if m.isfile() else None))
            fh.close()
        else:
            tf = tarfile.open(p)
            members = [(m, tf.extractfile(m).read() if m.isfile() else None) for m in tf.getmembers()]
        files, links = {}, {}
        for m, data in members:
            base = os.path.basename(m.name)
            if m.issym():
                links[base] = os.path.basename(m.linkname)
            elif data is not None and ".so" in base:
                files[base] = data
        for k, v in files.items():
            pool.setdefault(k, v)
        for name, target in links.items():
            if target in files:
                pool.setdefault(name, files[target])
    return pool


def main():
    need = sorted(os.listdir(SRC))
    pool = extract_all()
    print(f"依赖池 {len(pool)} 个，上一版需要 {len(need)} 个")

    missing, written = [], 0
    for n in need:
        orig, dstname = TRANS.get(n, (n, n))
        data = pool.get(orig) or pool.get(n)
        if data is None:
            missing.append((n, orig))
            continue
        open(os.path.join(OUT, dstname), "wb").write(data)
        written += 1
    print(f"落地 {written} 个，缺 {len(missing)}")
    for n, o in missing:
        print("  缺:", n, "<-", o)

    # 改 DT_NEEDED 字符串
    print("\n=== 原地改 DT_NEEDED ===")
    touched = 0
    for f in sorted(os.listdir(OUT)):
        ch = patch_needed(os.path.join(OUT, f))
        if ch:
            touched += 1
            print(f"  {f}: " + ", ".join(f"{a}->{b}" for a, b in ch))
    print(f"共 {touched} 个文件被改名字")

    # 自检
    print("\n=== 自检 ===")
    present = set(os.listdir(OUT))
    SYSTEM = {"libc.so", "libm.so", "libdl.so", "liblog.so", "libandroid.so", "libstdc++.so"}
    bad = 0
    for f in sorted(present):
        out = subprocess.run(["readelf", "-d", os.path.join(OUT, f)],
                             capture_output=True, text=True).stdout
        for d in re.findall(r"\(NEEDED\).*\[([^\]]+)\]", out):
            if d in SYSTEM:
                continue
            if d not in present:
                print(f"  [缺] {f} -> {d}")
                bad += 1
    total = sum(os.path.getsize(os.path.join(OUT, f)) for f in present) / 1048576
    print(f"文件 {len(present)} 个 / {total:.1f} MB / 依赖缺口 {bad}")


if __name__ == "__main__":
    main()