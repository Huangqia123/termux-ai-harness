#!/usr/bin/env python3
# Pure-code promo video generator for Termux AI Harness 2.0.0 (1080x1920, 30fps).
# Renders frames with Pillow, synthesizes audio with numpy, encodes with ffmpeg.
import math, os, subprocess, sys, wave
import numpy as np
from PIL import Image, ImageDraw, ImageFont

W, H = 1080, 1920
FPS = 30
DUR = 24.0
N = int(FPS * DUR)
OUT = os.environ.get("OUT_MP4", "/home/user/Doubao/chats/117467409666050/TermuxAIHarness-2.0.0-Douyin.mp4")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOGO = Image.open(os.path.join(ROOT, "build/icons/512x512.png")).convert("RGBA")
SHOT = Image.open(os.path.join(ROOT, "docs/img/ui-desktop.png")).convert("RGB")

BG = (4, 9, 10)
CARD = (10, 21, 19)
CARD2 = (12, 27, 24)
LINE = (34, 63, 54)
MINT = (67, 227, 155)
MINT_D = (26, 122, 86)
MINT_DARK = (10, 42, 31)
WHITE = (235, 248, 242)
MUTED = (126, 154, 144)
DIM = (72, 104, 94)
GOLD = (246, 200, 106)
CORAL = (255, 132, 120)

CHAKRA_B = "/home/user/Doubao/chats/117467409666050/termux-ai-harness/build/fonts/ChakraPetch-Bold.ttf"
CHAKRA_M = "/home/user/Doubao/chats/117467409666050/termux-ai-harness/build/fonts/ChakraPetch-Medium.ttf"
CJK_B = "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc"
CJK_M = "/usr/share/fonts/opentype/noto/NotoSansCJK-Medium.ttc"
MONO_B = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
MONO_R = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"

_fonts = {}
def font(path, size, index=0):
    key = (path, size, index)
    if key not in _fonts:
        _fonts[key] = ImageFont.truetype(path, size, index=index)
    return _fonts[key]

def cjk_b(s): return font(CJK_B, s, 2)
def cjk_m(s): return font(CJK_M, s, 2)
def chak(s): return font(CHAKRA_B, s)
def chakm(s): return font(CHAKRA_M, s)
def mono_b(s): return font(MONO_B, s)
def mono_r(s): return font(MONO_R, s)

def clamp(x, a=0.0, b=1.0): return max(a, min(b, x))
def ease_out(x):
    x = clamp(x); return 1 - (1 - x) ** 3
def ease_in_out(x):
    x = clamp(x); return 3 * x * x - 2 * x * x * x
def ease_back(x):
    x = clamp(x); c1 = 1.70158; c3 = c1 + 1
    return 1 + c3 * (x - 1) ** 3 + c1 * (x - 1) ** 2

# ---- precomputed background and glow ----
def build_bg():
    y, x = np.mgrid[0:H, 0:W].astype(np.float32)
    nx, ny = x / W, y / H
    base = np.zeros((H, W, 3), np.float32)
    base[..., 0] = 4 + 4 * (1 - ny)
    base[..., 1] = 9 + 11 * (1 - ny)
    base[..., 2] = 10 + 12 * (1 - ny)
    # top-left mint glow
    d = np.sqrt(((nx - 0.18) / 0.75) ** 2 + ((ny - 0.14) / 0.55) ** 2)
    g = np.clip(1 - d, 0, 1) ** 2.2
    base[..., 0] += 4 * g; base[..., 1] += 46 * g; base[..., 2] += 32 * g
    # bottom-right teal glow
    d = np.sqrt(((nx - 0.9) / 0.85) ** 2 + ((ny - 0.9) / 0.6) ** 2)
    g = np.clip(1 - d, 0, 1) ** 2.4
    base[..., 0] += 2 * g; base[..., 1] += 24 * g; base[..., 2] += 28 * g
    # subtle grid
    img = Image.fromarray(np.clip(base, 0, 255).astype(np.uint8), "RGB")
    grid = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grid)
    for gx in range(0, W, 90):
        gd.line([(gx, 0), (gx, H)], fill=(93, 160, 136, 12), width=1)
    for gy in range(0, H, 90):
        gd.line([(0, gy), (W, gy)], fill=(93, 160, 136, 10), width=1)
    # vignette
    v = np.clip(1 - np.sqrt(((nx - .5) / .78) ** 2 + ((ny - .5) / .82) ** 2), 0, 1)
    vig = Image.fromarray(np.clip(v[..., None] * 255, 0, 255).astype(np.uint8).repeat(3, axis=2), "RGB")
    img = Image.alpha_composite(img.convert("RGBA"), grid).convert("RGB")
    # apply gentle vignette by multiplying
    arr = np.asarray(img).astype(np.float32) * (0.72 + 0.28 * v[..., None])
    return Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGB")

BG_IMG = build_bg()

def make_glow(color=(67, 227, 155), size=512):
    y, x = np.mgrid[0:size, 0:size].astype(np.float32)
    c = (size - 1) / 2
    r = np.sqrt((x - c) ** 2 + (y - c) ** 2) / (size * 0.5)
    a = np.clip(1 - r, 0, 1) ** 2.2
    rgba = np.zeros((size, size, 4), np.uint8)
    rgba[..., 0], rgba[..., 1], rgba[..., 2] = color
    rgba[..., 3] = (a * 150).astype(np.uint8)
    return Image.fromarray(rgba, "RGBA")

GLOW_MINT = make_glow((67, 227, 155))
GLOW_TEAL = make_glow((45, 212, 191))
GLOW_GOLD = make_glow((246, 200, 106))

def paste_glow(img, cx, cy, radius, glow=GLOW_MINT, alpha=0.5):
    g = glow.resize((int(radius * 2), int(radius * 2)), Image.BILINEAR)
    if alpha < 0.999:
        a = g.getchannel("A").point(lambda v: int(v * alpha))
        g.putalpha(a)
    img.paste(g, (int(cx - radius), int(cy - radius)), g)

def text(d, xy, s, f, fill=WHITE, anchor="la", **kw):
    d.text(xy, s, font=f, fill=fill, anchor=anchor, **kw)

def rounded(d, box, r, fill=None, outline=None, width=2):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)

def pill(d, cx, y, s, f, fg=WHITE, bg=CARD2, border=LINE, padx=26, h=58):
    tw = d.textlength(s, font=f)
    w = int(tw + padx * 2)
    x0 = int(cx - w / 2)
    rounded(d, (x0, y, x0 + w, y + h), h // 2, fill=bg, outline=border, width=2)
    text(d, (cx, y + h / 2 - 1), s, f, fg, anchor="mm")

def rounded_image(img, src, box, radius=28, border=None, bw=2):
    x0, y0, x1, y1 = map(int, box)
    w, h = x1 - x0, y1 - y0
    im = src.resize((w, h), Image.LANCZOS).convert("RGBA")
    mask = Image.new("L", (w, h), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, w - 1, h - 1), radius=radius, fill=255)
    img.paste(im, (x0, y0), mask)
    if border:
        ImageDraw.Draw(img, "RGBA").rounded_rectangle((x0, y0, x1, y1), radius=radius, outline=border, width=bw)

def wrap_text(d, s, f, maxw):
    lines, cur = [], ""
    for ch in s:
        if ch == "\n":
            lines.append(cur); cur = ""; continue
        if d.textlength(cur + ch, font=f) > maxw and cur:
            lines.append(cur); cur = ch
        else:
            cur += ch
    if cur: lines.append(cur)
    return lines

def scene_fade(img, t, start, end, fade=0.35):
    # dark veil for quick in/out transition
    a = 0
    if t < start + fade: a = int(180 * (1 - (t - start) / fade))
    if t > end - fade: a = max(a, int(180 * ((t - (end - fade)) / fade)))
    if a > 0:
        ov = Image.new("RGBA", (W, H), (2, 6, 7, clamp(a, 0, 180)))
        img.paste(ov, (0, 0), ov)

# ---- scene 1: hero ----
def scene1(t):
    img = BG_IMG.copy()
    d = ImageDraw.Draw(img, "RGBA")
    lt = t
    paste_glow(img, 540 + 50 * math.sin(lt * 0.8), 590, 540, GLOW_MINT, 0.45 + 0.08 * math.sin(lt * 1.4))
    # logo pop
    p = ease_back(clamp(lt / 0.8))
    sz = int(300 * (0.78 + 0.22 * p))
    a = clamp(lt / 0.45)
    logo = LOGO.resize((sz, sz), Image.LANCZOS)
    if a < 1:
        logo.putalpha(logo.getchannel("A").point(lambda v: int(v * a)))
    img.paste(logo, (540 - sz // 2, 420 - sz // 2), logo)
    # thin ring
    rr = 190 + 18 * ease_out(clamp(lt / 1.2))
    d.ellipse((540 - rr, 420 - rr, 540 + rr, 420 + rr), outline=(67, 227, 155, 42), width=2)

    y = 720 + int(28 * (1 - ease_out(clamp((lt - 0.25) / 0.8))))
    text(d, (540, y), "TERMUX AI", chak(112), WHITE, anchor="ma")
    # HARNESS letterspaced
    letters = list("HARNESS")
    f = chakm(54)
    total = sum(d.textlength(c, font=f) for c in letters) + 18 * (len(letters) - 1)
    x = 540 - total / 2
    for c in letters:
        text(d, (x, 865), c, f, MINT, anchor="la")
        x += d.textlength(c, font=f) + 18
    d.line((360, 962, 720, 962), fill=(67, 227, 155, 90), width=2)
    pill(d, 540, 1002, "v2.0.0  ·  移动端扩展版", cjk_b(32), GOLD, MINT_DARK, (67, 227, 155, 130), padx=34, h=68)

    a2 = ease_out(clamp((lt - 0.8) / 0.8))
    sub = "把任何一台机器，变成离线 AI 终端"
    text(d, (540, 1140 + int(16 * (1 - a2))), sub, cjk_m(44), (225, 243, 235, int(235 * a2)), anchor="ma")
    text(d, (540, 1220), "无 API Key  ·  不上传一句话  ·  全程 127.0.0.1", cjk_m(28), MUTED, anchor="ma")

    # terminal mini banner bottom
    b = ease_out(clamp((lt - 1.2) / 0.8))
    y0 = 1530 + int(40 * (1 - b))
    rounded(d, (170, y0, 910, y0 + 150), 26, fill=(8, 18, 16, int(220 * b)), outline=(67, 227, 155, int(80 * b)), width=2)
    text(d, (220, y0 + 34), "$", mono_b(34), MINT)
    text(d, (262, y0 + 34), "termuxai-harness", mono_b(34), WHITE)
    text(d, (220, y0 + 88), "→ 离线聊天 + 命令执行 + 人类确认", cjk_m(28), (160, 190, 178, int(230 * b)))
    text(d, (540, 1750), "100% LOCAL  ·  MIT  ·  OPEN SOURCE", chakm(24), DIM, anchor="ma")
    scene_fade(img, t, 0, 3.2)
    return img

# ---- scene 2: terminal ----
def scene2(t):
    lt = t - 3.2
    img = BG_IMG.copy()
    d = ImageDraw.Draw(img, "RGBA")
    paste_glow(img, 860, 480, 460, GLOW_TEAL, 0.28)
    # heading
    text(d, (70, 170), "是终端，", cjk_b(74), WHITE)
    text(d, (70 + d.textlength("是终端，", font=cjk_b(74)), 170), "也是 AI 搭档", cjk_b(74), MINT)
    text(d, (74, 272), "自然语言 → 命令 → 你点头才执行", cjk_m(30), MUTED)
    d.line((74, 330, 250, 330), fill=MINT, width=4)

    # terminal card
    cy0 = 390 + int(30 * (1 - ease_out(clamp(lt / 0.5))))
    x0, y0, x1, y1 = 64, cy0, 1016, cy0 + 900
    rounded(d, (x0 + 10, y0 + 16, x1 + 10, y1 + 16), 34, fill=(0, 0, 0, 100))
    rounded(d, (x0, y0, x1, y1), 34, fill=(7, 17, 15, 238), outline=(67, 227, 155, 95), width=2)
    d.line((x0, y0 + 74, x1, y0 + 74), fill=(67, 227, 155, 48), width=2)
    for i, c in enumerate([(255, 110, 100), (246, 200, 106), (67, 227, 155)]):
        d.ellipse((x0 + 30 + i * 30, y0 + 28, x0 + 48 + i * 30, y0 + 46), fill=c + (230,))
    text(d, (x0 + 140, y0 + 37), "termux — termuxai-harness", mono_r(24), MUTED, anchor="lm")

    mono = mono_b(32)
    cjk32 = cjk_m(32)
    lines = [
        (0.15, "$ termuxai-harness", MINT, mono),
        (0.65, "Task> 看看当前目录里最大的文件", WHITE, cjk32),
        (1.20, "generated>", (120, 150, 140), mono_r(28)),
        (1.40, "CMD: ls -S | head -n 1", GOLD, mono),
        (1.95, "run it? [y/N]  y", WHITE, mono),
        (2.45, "--- output ---", (110, 144, 132), mono_r(28)),
        (2.62, "qwen2.5-3b-instruct-q4_k_m.gguf", MINT, mono),
        (3.02, "exit code: 0", (110, 144, 132), mono_r(28)),
    ]
    yy = y0 + 120
    for ti, s, col, fn in lines:
        if lt < ti: break
        p = clamp((lt - ti) / 0.45)
        n = max(1, int(len(s) * p))
        text(d, (x0 + 48, yy), s[:n], fn, col)
        if s.startswith("CMD:"):
            text(d, (x0 + 48, yy), s[:n], fn, GOLD)
        yy += 82
    if lt > 3.2:
        cursor = "█" if int((lt * 2.5) % 2) == 0 else " "
        text(d, (x0 + 48, yy), "Task> " + cursor, mono_b(32), MINT)

    # bottom feature pills
    tags = [("命令先给你看", 190), ("按 y 才执行", 565), ("不出网卡", 870)]
    for i, (s, cx) in enumerate(tags):
        a = ease_out(clamp((lt - 1.0 - i * 0.15) / 0.5))
        if a <= 0: continue
        pill(d, cx, 1370 + int(26 * (1 - a)), s, cjk_m(28), (210, 238, 227, int(240 * a)), (10, 28, 23, int(230 * a)), (67, 227, 155, int(80 * a)), padx=34, h=64)
    text(d, (540, 1510), "递归删除 / 格式化 / 关机 —— 直接拒绝", cjk_m(28), MUTED, anchor="ma")
    scene_fade(img, t, 3.2, 7.0)
    return img

# ---- scene 3: platforms ----
def scene3(t):
    lt = t - 7.0
    img = BG_IMG.copy()
    d = ImageDraw.Draw(img, "RGBA")
    paste_glow(img, 190, 520, 380, GLOW_MINT, 0.22)
    text(d, (70, 166), "2.0.0", chak(108), MINT)
    text(d, (70 + d.textlength("2.0.0", font=chak(108)) + 28, 196), "全平台覆盖", cjk_b(66), WHITE)
    text(d, (74, 296), "桌面端 + Android + iOS / iPadOS + HarmonyOS NEXT", cjk_m(29), MUTED)

    cards = [
        ("ANDROID", "APK", "完整本地推理 · Termux + APK", MINT, False),
        ("WINDOWS", "X64 ZIP", "解压即用 · PowerShell 原生实现", MINT, False),
        ("MACOS", "ARM64 / X64", "Apple 芯片与 Intel 双包", MINT, False),
        ("LINUX", "APPIMAGE", "单文件 AppImage · 不挑发行版", MINT, False),
        ("IOS / IPADOS", "IPA · UNSIGNED", "SwiftUI + WKWebView 外壳", GOLD, True),
        ("HARMONYOS NEXT", "HAP · UNSIGNED", "ArkUI Web 外壳 · 手机 / 平板", GOLD, True),
    ]
    y = 390
    for i, (name, fmt, desc, col, is_new) in enumerate(cards):
        a = ease_out(clamp((lt - i * 0.16) / 0.55))
        if a <= 0: continue
        xoff = int(-60 * (1 - a))
        ycard = y + i * 170 + int(26 * (1 - a))
        rounded(d, (70 + xoff, ycard, 1010 + xoff, ycard + 148), 26, fill=(9, 22, 19, int(235 * a)), outline=col + (int((140 if is_new else 54) * a),), width=2 if not is_new else 3)
        # icon tile
        rounded(d, (96 + xoff, ycard + 36, 172 + xoff, ycard + 112), 20, fill=col + (int(32 * a),), outline=col + (int(90 * a),), width=2)
        glyph = {"ANDROID": "A", "WINDOWS": "W", "MACOS": "M", "LINUX": "L", "IOS / IPADOS": "i", "HARMONYOS NEXT": "H"}[name]
        text(d, (134 + xoff, ycard + 74), glyph, chak(36), col + (int(240 * a),), anchor="mm")
        text(d, (198 + xoff, ycard + 34), name, chakm(32), (238, 248, 243, int(245 * a)))
        text(d, (198 + xoff, ycard + 84), desc, cjk_m(25), (150, 178, 167, int(235 * a)))
        # right badge
        bw = int(d.textlength(fmt, font=mono_b(21)) + 30)
        bx1 = 976 + xoff; bx0 = bx1 - bw
        rounded(d, (bx0, ycard + 26, bx1, ycard + 66), 20, fill=col + (int(26 * a),), outline=col + (int(100 * a),), width=1)
        text(d, ((bx0 + bx1) / 2, ycard + 45), fmt, mono_b(21), col + (int(245 * a),), anchor="mm")
        if is_new:
            rounded(d, (bx0, ycard + 78, bx1, ycard + 112), 17, fill=(246, 200, 106, int(30 * a)), outline=(246, 200, 106, int(90 * a)), width=1)
            text(d, ((bx0 + bx1) / 2, ycard + 95), "NEW · 2.0.0", chakm(18), GOLD + (int(245 * a),), anchor="mm")
        y = y  # y is fixed; stagger below
    # note
    a = ease_out(clamp((lt - 1.35) / 0.6))
    ny = 1440 + int(24 * (1 - a))
    rounded(d, (70, ny, 1010, ny + 196), 26, fill=(20, 34, 28, int(225 * a)), outline=(246, 200, 106, int(90 * a)), width=2)
    text(d, (100, ny + 30), "移动端说明", cjk_b(30), GOLD + (int(245 * a),))
    text(d, (100, ny + 84), "IPA / HAP 均未签名，需手动签名后安装", cjk_m(27), (210, 232, 222, int(230 * a)))
    text(d, (100, ny + 128), "当前为原生外壳 + 内置网页界面；独立 llama.cpp 推理后续接入", cjk_m(24), (160, 188, 176, int(225 * a)))
    scene_fade(img, t, 7.0, 11.0)
    return img

# ---- scene 4: screenshot ----
def scene4(t):
    lt = t - 11.0
    img = BG_IMG.copy()
    d = ImageDraw.Draw(img, "RGBA")
    paste_glow(img, 540, 900, 520, GLOW_TEAL, 0.24)
    text(d, (70, 160), "实机界面", cjk_b(64), WHITE)
    text(d, (70, 252), "LINUX x86_64  ·  本地模型  ·  无网络也工作", cjk_m(26), MINT)
    d.line((70, 304, 1010, 304), fill=(67, 227, 155, 45), width=2)
    # window card floats
    a = ease_out(clamp(lt / 0.6))
    off = int(24 * (1 - a)) + int(6 * math.sin(lt * 1.7))
    x0, y0, x1, y1 = 54, 360 + off, 1026, 360 + off + 742
    rounded(d, (x0 + 8, y0 + 18, x1 + 8, y1 + 18), 32, fill=(0, 0, 0, 120))
    rounded(d, (x0, y0, x1, y1), 30, fill=(9, 20, 17, 248), outline=(67, 227, 155, 100), width=2)
    # title bar
    for i, c in enumerate([(255, 110, 100), (246, 200, 106), (67, 227, 155)]):
        d.ellipse((x0 + 28 + i * 26, y0 + 22, x0 + 44 + i * 26, y0 + 38), fill=c + (230,))
    text(d, (x0 + 130, y0 + 30), "Termux AI Harness 2.0.0 — Linux x86_64", mono_r(22), MUTED, anchor="lm")
    # live pill
    rounded(d, (x0 + 742, y0 + 12, x0 + 950, y0 + 48), 18, fill=(12, 44, 33, 220), outline=(67, 227, 155, 120), width=1)
    d.ellipse((x0 + 758, y0 + 24, x0 + 770, y0 + 36), fill=MINT)
    text(d, (x0 + 780, y0 + 30), "127.0.0.1:8080", mono_b(18), MINT, anchor="lm")
    # screenshot
    shot = SHOT.resize((928, 678), Image.LANCZOS).convert("RGBA")
    mask = Image.new("L", shot.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, shot.size[0] - 1, shot.size[1] - 1), radius=18, fill=255)
    img.paste(shot, (x0 + 24, y0 + 56), mask)
    d.rounded_rectangle((x0 + 24, y0 + 56, x0 + 24 + 928, y0 + 56 + 678), radius=18, outline=(67, 227, 155, 60), width=1)

    # captions
    a2 = ease_out(clamp((lt - 0.7) / 0.6))
    cy = 1180 + int(28 * (1 - a2))
    text(d, (540, cy), "打开即聊天", chak(48) if False else cjk_b(48), MINT, anchor="ma")
    text(d, (540, cy + 72), "自动扫本地 GGUF · 自动拉起 llama-server", cjk_m(30), (220, 240, 232, int(240 * a2)), anchor="ma")
    pills = [("离线推理", 250), ("深度思考", 540), ("联网搜索", 830)]
    for i, (s, cx) in enumerate(pills):
        pill(d, cx, cy + 168 + int(18 * (1 - a2)), s, cjk_m(27), (220, 244, 233, int(240 * a2)), (11, 30, 24, int(230 * a2)), (67, 227, 155, int(85 * a2)), padx=32, h=58)
    text(d, (540, 1638), "请求只到 127.0.0.1，不上传，不按 token 计费", cjk_m(26), MUTED, anchor="ma")
    scene_fade(img, t, 11.0, 15.0)
    return img

# ---- scene 5: features ----
def icon_for(d, kind, cx, cy, col):
    # simple code-drawn icons inside 84px circle
    d.ellipse((cx - 38, cy - 38, cx + 38, cy + 38), fill=col + (28,), outline=col + (110,), width=2)
    if kind == "offline":
        d.rounded_rectangle((cx - 16, cy - 4, cx + 16, cy + 22), 4, outline=col + (240,), width=3)
        d.arc((cx - 13, cy - 22, cx + 13, cy + 8), 180, 360, fill=col + (240,), width=3)
    elif kind == "think":
        for i, r in enumerate([8, 12, 16]):
            d.ellipse((cx - r, cy - r, cx + r, cy + r), outline=col + (220 - i * 30,), width=2)
        for ang in range(0, 360, 60):
            x = cx + 24 * math.cos(math.radians(ang)); y = cy + 24 * math.sin(math.radians(ang))
            d.ellipse((x - 2, y - 2, x + 2, y + 2), fill=col + (230,))
    elif kind == "web":
        d.ellipse((cx - 22, cy - 22, cx + 22, cy + 22), outline=col + (240,), width=3)
        d.ellipse((cx - 10, cy - 22, cx + 10, cy + 22), outline=col + (200,), width=2)
        d.line((cx - 22, cy, cx + 22, cy), fill=col + (220,), width=2)
        d.line((cx, cy - 22, cx, cy + 22), fill=col + (220,), width=2)
    elif kind == "human":
        text(d, (cx, cy - 2), ">_", mono_b(26), col + (245,), anchor="mm")
    elif kind == "vision":
        d.ellipse((cx - 24, cy - 14, cx + 24, cy + 14), outline=col + (240,), width=3)
        d.ellipse((cx - 8, cy - 8, cx + 8, cy + 8), fill=col + (230,))
    elif kind == "page":
        d.rounded_rectangle((cx - 17, cy - 22, cx + 17, cy + 22), 4, outline=col + (240,), width=3)
        for i in range(3):
            d.line((cx - 9, cy - 10 + i * 10, cx + 9, cy - 10 + i * 10), fill=col + (220,), width=2)

def scene5(t):
    lt = t - 15.0
    img = BG_IMG.copy()
    d = ImageDraw.Draw(img, "RGBA")
    paste_glow(img, 820, 900, 480, GLOW_MINT, 0.20)
    text(d, (70, 168), "为「真的能用」而设计", cjk_b(64), WHITE)
    text(d, (74, 260), "不是又一个聊天框套壳", cjk_m(30), MUTED)
    d.line((74, 318, 250, 318), fill=MINT, width=4)
    feats = [
        ("offline", "完全离线", "推理在本机，请求不出网卡\n断网、飞行模式照常工作", MINT),
        ("think", "深度思考", "先想再答，思考过程单独展示\n支持 Qwen3 / R1 蒸馏", MINT),
        ("web", "联网搜索", "Bing → DuckDuckGo → Wiki\n无需 API Key，免费即用", MINT),
        ("human", "人在回路", "CMD 先展示，按 y 才执行\n危险命令直接拒绝", GOLD),
        ("vision", "看图理解", "粘贴截图即可提问\n支持 Qwen2.5-VL 模型", MINT),
        ("page", "网页阅读", "给个网址，离屏打开取正文\nJS 渲染后的内容也能读", MINT),
    ]
    for i, (kind, title, desc, col) in enumerate(feats):
        col_i, row_i = i % 2, i // 2
        a = ease_out(clamp((lt - i * 0.14) / 0.55))
        if a <= 0: continue
        x0 = 70 + col_i * 490
        y0 = 380 + row_i * 310 + int(30 * (1 - a))
        rounded(d, (x0, y0, x0 + 450, y0 + 270), 28, fill=(8, 20, 17, int(232 * a)), outline=(67, 227, 155, int(48 * a)), width=2)
        icon_for(d, kind, x0 + 68, y0 + 68, col)
        text(d, (x0 + 34, y0 + 128), title, cjk_b(36), (238, 248, 243, int(245 * a)))
        for j, line in enumerate(desc.split("\n")):
            text(d, (x0 + 34, y0 + 186 + j * 34), line, cjk_m(23), (148, 176, 165, int(230 * a)))
    scene_fade(img, t, 15.0, 19.0)
    return img

# ---- scene 6: outro ----
def scene6(t):
    lt = t - 19.0
    img = BG_IMG.copy()
    d = ImageDraw.Draw(img, "RGBA")
    paste_glow(img, 540, 540 + 20 * math.sin(lt * 1.2), 520, GLOW_MINT, 0.42 + 0.08 * math.sin(lt * 1.8))
    # logo
    a = ease_back(clamp(lt / 0.7))
    sz = int(230 * (0.85 + 0.15 * a))
    logo = LOGO.resize((sz, sz), Image.LANCZOS)
    img.paste(logo, (540 - sz // 2, 350 - sz // 2), logo)
    text(d, (540, 500), "TERMUX AI", chak(88), WHITE, anchor="ma")
    # TM at top right of AI
    tw = d.textlength("TERMUX AI", font=chak(88))
    text(d, (540 + tw / 2 - 30, 504), "TM", chak(22), MINT)
    # HARNESS spaced
    letters = list("HARNESS"); f = chakm(42)
    total = sum(d.textlength(c, font=f) for c in letters) + 14 * (len(letters) - 1)
    x = 540 - total / 2
    for c in letters:
        text(d, (x, 620), c, f, MINT, anchor="la")
        x += d.textlength(c, font=f) + 14

    # version big
    a2 = ease_out(clamp((lt - 0.3) / 0.7))
    yy = 760 + int(26 * (1 - a2))
    text(d, (540, yy), "v2.0.0", chak(132), MINT, anchor="ma")
    text(d, (540, yy + 170), "现已发布", cjk_b(58), (238, 248, 243, int(245 * a2)), anchor="ma")
    d.line((360, yy + 275, 720, yy + 275), fill=(67, 227, 155, 100), width=2)

    # repo and site
    a3 = ease_out(clamp((lt - 0.8) / 0.7))
    box_y = yy + 330 + int(20 * (1 - a3))
    rounded(d, (90, box_y, 990, box_y + 230), 28, fill=(8, 20, 17, int(228 * a3)), outline=(67, 227, 155, int(80 * a3)), width=2)
    text(d, (126, box_y + 34), "GITHUB", chakm(22), DIM + (int(255 * a3),))
    text(d, (126, box_y + 70), "github.com/Huangqia123/termux-ai-harness", mono_b(27), WHITE + (int(245 * a3),))
    text(d, (126, box_y + 130), "官网", cjk_m(22), DIM + (int(255 * a3),))
    text(d, (126, box_y + 164), "huangqia123.github.io/termux-ai-harness", mono_r(25), MINT + (int(240 * a3),))

    a4 = ease_out(clamp((lt - 1.3) / 0.6))
    pill(d, 540, box_y + 290 + int(16 * (1 - a4)), "全平台 7 个安装包  ·  SHA256 已校验", cjk_m(28), (238, 248, 243, int(240 * a4)), (10, 30, 24, int(230 * a4)), (67, 227, 155, int(90 * a4)), padx=34, h=64)
    text(d, (540, box_y + 410), "本地 AI，握在自己手里。", cjk_b(42), (225, 243, 235, int(240 * a4)), anchor="ma")
    text(d, (540, 1765), "Termux AI Harness  ·  MIT License  ·  Built with llama.cpp", chakm(21), DIM, anchor="ma")
    scene_fade(img, t, 19.0, 24.0, fade=0.45)
    return img

SCENES = [(0.0, scene1), (3.2, scene2), (7.0, scene3), (11.0, scene4), (15.0, scene5), (19.0, scene6)]

def render_frame(t):
    fn = scene1
    for st, f in SCENES:
        if t >= st: fn = f
    img = fn(t)
    d = ImageDraw.Draw(img, "RGBA")
    # watermark + progress bar
    text(d, (40, 34), "TERMUX AI HARNESS", chakm(19), (126, 154, 144, 170))
    text(d, (W - 40, 34), "2.0.0", chak(19), (67, 227, 155, 190), anchor="ra")
    d.rectangle((0, H - 8, W, H), fill=(10, 26, 22, 220))
    d.rectangle((0, H - 8, int(W * clamp(t / DUR)), H), fill=MINT)
    return img

def make_audio(path):
    sr = 44100
    n = int(sr * DUR)
    t = np.arange(n, dtype=np.float32) / sr
    # 100 BPM, 2.4s per bar, 10 bars; chords (root, third, fifth, seventh)
    chords = [
        (110.00, 261.63, 329.63, 392.00),  # Am7-ish
        (87.31, 220.00, 349.23, 329.63),   # Fmaj7
        (130.81, 329.63, 392.00, 493.88),  # Cmaj7
        (98.00, 246.94, 293.66, 329.63),   # G6
    ]
    pad = np.zeros(n, dtype=np.float32)
    bass = np.zeros(n, dtype=np.float32)
    arp = np.zeros(n, dtype=np.float32)
    bar = DUR / 10.0
    for b in range(10):
        ch = chords[(b // 2) % 4]
        s, e = int(b * bar * sr), int((b + 1) * bar * sr)
        tt = t[s:e]
        env = np.minimum(1.0, (tt - b * bar) / 0.35) * np.minimum(1.0, (b * bar + bar - tt) / 0.35)
        local = np.zeros(e - s, dtype=np.float32)
        for k, f in enumerate(ch[1:]):
            local += 0.12 * np.sin(2 * np.pi * f * tt + k * 0.7)
            local += 0.04 * np.sin(2 * np.pi * f * 2.0 * tt)
        pad[s:e] += local * env
        # bass pulse on beats
        for beat in range(4):
            tb = b * bar + beat * 0.6
            i0 = int(tb * sr); i1 = min(n, i0 + int(0.5 * sr))
            lt = np.arange(i1 - i0, dtype=np.float32) / sr
            f0 = ch[0] / 2 if beat % 2 else ch[0]
            bass[i0:i1] += 0.32 * np.sin(2 * np.pi * f0 * lt) * np.exp(-lt * 7.5)
        # arp on eighth notes
        for ev in range(8):
            tb = b * bar + ev * 0.3
            i0 = int(tb * sr); i1 = min(n, i0 + int(0.45 * sr))
            lt = np.arange(i1 - i0, dtype=np.float32) / sr
            f0 = ch[(ev + b) % 4] * (2 if ev % 4 == 3 else 1)
            arp[i0:i1] += 0.10 * np.sin(2 * np.pi * f0 * lt) * np.exp(-lt * 9.0) * (0.7 if ev % 2 else 1.0)
    # soft kick on each beat (global) and fade
    kick = np.zeros(n, dtype=np.float32)
    for i in range(40):
        tb = i * 0.6
        i0 = int(tb * sr); i1 = min(n, i0 + int(0.22 * sr))
        lt = np.arange(i1 - i0, dtype=np.float32) / sr
        kick[i0:i1] += 0.22 * np.sin(2 * np.pi * (58 + 35 * np.exp(-lt * 30)) * lt) * np.exp(-lt * 18)
    # riser at scene transitions
    for st in [3.2, 7.0, 11.0, 15.0, 19.0]:
        i0 = int((st - 0.3) * sr); i1 = int(st * sr)
        lt = np.arange(i1 - i0, dtype=np.float32) / sr
        riser = 0.06 * np.sin(2 * np.pi * (200 + 900 * lt / 0.3) * lt) * (lt / 0.3) ** 2
        pad[i0:i1] += riser
    mix = pad * 0.55 + bass * 0.65 + arp * 0.55 + kick
    # fade in/out and soft clip
    fade = np.ones(n, dtype=np.float32)
    fi = int(0.4 * sr); fo = int(0.8 * sr)
    fade[:fi] = np.linspace(0, 1, fi)
    fade[-fo:] = np.linspace(1, 0, fo)
    mix *= fade
    mix = np.tanh(mix * 1.1) * 0.75
    stereo = np.stack([mix, np.roll(mix, 90) * 0.92], axis=1)
    pcm = np.clip(stereo * 32767, -32767, 32767).astype(np.int16)
    with wave.open(path, "wb") as wf:
        wf.setnchannels(2); wf.setsampwidth(2); wf.setframerate(sr); wf.writeframes(pcm.tobytes())

def main():
    wav = "/tmp/promo_200_audio.wav"
    print("synth audio...", flush=True)
    make_audio(wav)
    print("encode video...", flush=True)
    cmd = ["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-", "-i", wav,
           "-c:v", "libx264", "-preset", "medium", "-crf", "19", "-pix_fmt", "yuv420p", "-profile:v", "high", "-level", "4.2",
           "-c:a", "aac", "-b:a", "160k", "-t", str(DUR), "-movflags", "+faststart", OUT]
    p = subprocess.Popen(cmd, stdin=subprocess.PIPE)
    for i in range(N):
        img = render_frame(i / FPS)
        p.stdin.write(img.tobytes())
        if i % 60 == 0:
            print(f"frame {i}/{N}", flush=True)
    p.stdin.close()
    rc = p.wait()
    if rc != 0:
        print("ffmpeg failed", rc); sys.exit(rc)
    print("done", OUT, os.path.getsize(OUT), flush=True)

if __name__ == "__main__":
    main()
