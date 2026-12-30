#!/usr/bin/env python3
"""Generate original CineSub AI PNG icons (normal/hover/pressed/active), branding, ICO, and Inno Setup BMPs."""

from pathlib import Path
import json
import math
from PIL import Image, ImageDraw, ImageFilter, ImageEnhance, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ARTIFACT_LOGO = Path("/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/d27523d8-e3cd-4b2e-9e84-8badaca6574d/cinesub_logo_1798623913093.jpg")
ARTIFACT_HERO = Path("/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/d27523d8-e3cd-4b2e-9e84-8badaca6574d/cinesub_hero_banner_1798623909938.jpg")

BRAND_DIR = ROOT / "assets" / "branding"
ICON_DIR = ROOT / "assets" / "icons"
SKIN_DIR = ROOT / "assets" / "skins"
DOCS_ASSETS = ROOT / "docs" / "assets"

for d in (BRAND_DIR, ICON_DIR, SKIN_DIR, DOCS_ASSETS):
    d.mkdir(parents=True, exist_ok=True)


def make_rounded_mask(size: tuple[int, int], radius: int) -> Image.Image:
    w, h = size
    scale = 4
    mask = Image.new("L", (w * scale, h * scale), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle([0, 0, w * scale - 1, h * scale - 1], radius=radius * scale, fill=255)
    return mask.resize(size, Image.Resampling.LANCZOS)


def process_branding():
    if ARTIFACT_LOGO.exists():
        raw = Image.open(ARTIFACT_LOGO).convert("RGBA")
        w, h = raw.size
        # Tightly crop around the rounded glass emblem
        pad_x, pad_y = int(w * 0.16), int(h * 0.16)
        cropped = raw.crop((pad_x, pad_y, w - pad_x, h - pad_y))
        logo_512 = cropped.resize((512, 512), Image.Resampling.LANCZOS)
        mask = make_rounded_mask((512, 512), 112)
        logo_512.putalpha(mask)
    else:
        logo_512 = Image.new("RGBA", (512, 512), (18, 22, 32, 255))

    logo_512.save(BRAND_DIR / "logo-512.png")
    logo_512.save(DOCS_ASSETS / "logo.png")
    for sz in (256, 128, 64, 32):
        logo_512.resize((sz, sz), Image.Resampling.LANCZOS).save(BRAND_DIR / f"logo-{sz}.png")

    # Windows multi-resolution .ico
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    logo_512.save(BRAND_DIR / "app.ico", format="ICO", sizes=ico_sizes)

    # Hero banner
    if ARTIFACT_HERO.exists():
        hero = Image.open(ARTIFACT_HERO).convert("RGBA")
        hero = hero.resize((1280, 720), Image.Resampling.LANCZOS)
        # Subtle bottom gradient for clean text legibility
        grad = Image.new("RGBA", (1280, 720), (0, 0, 0, 0))
        gd = ImageDraw.Draw(grad)
        for y in range(460, 720):
            alpha = int(170 * ((y - 460) / 260.0) ** 1.4)
            gd.line([(0, y), (1280, y)], fill=(13, 15, 20, alpha))
        hero_out = Image.alpha_composite(hero, grad)
        hero_out.convert("RGB").save(BRAND_DIR / "hero-banner.png", optimize=True)
        hero_out.convert("RGB").save(DOCS_ASSETS / "hero-banner.png", optimize=True)

        # Inno Setup wizard sidebar image (164x314 BMP)
        sidebar = hero.resize((560, 314), Image.Resampling.LANCZOS)
        sx = (560 - 164) // 2
        sidebar = sidebar.crop((sx, 0, sx + 164, 314)).convert("RGBA")
        tint = Image.new("RGBA", (164, 314), (13, 15, 20, 110))
        sidebar = Image.alpha_composite(sidebar, tint)
        small_logo = logo_512.resize((88, 88), Image.Resampling.LANCZOS)
        sidebar.alpha_composite(small_logo, (38, 92))
        sidebar.convert("RGB").save(BRAND_DIR / "wizard-banner.bmp", format="BMP")

    # Inno Setup small header icon (55x58 BMP)
    wiz_small = Image.new("RGB", (55, 58), (18, 22, 32))
    wiz_small.paste(logo_512.resize((44, 44), Image.Resampling.LANCZOS), (5, 7), logo_512.resize((44, 44), Image.Resampling.LANCZOS))
    wiz_small.save(BRAND_DIR / "wizard-small.bmp", format="BMP")


# --- Vector-style Supersampled PNG Icon Drawing (256x256 -> 64x64) ---
S = 256
C = S // 2


def draw_icon_glyph(name: str, color: tuple[int, int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    w = 15

    if name == "play":
        d.polygon([(84, 58), (196, 128), (84, 198)], fill=color)
    elif name == "pause":
        d.rounded_rectangle([72, 58, 110, 198], radius=14, fill=color)
        d.rounded_rectangle([146, 58, 184, 198], radius=14, fill=color)
    elif name == "stop":
        d.rounded_rectangle([70, 70, 186, 186], radius=22, fill=color)
    elif name == "next":
        d.polygon([(64, 66), (156, 128), (64, 190)], fill=color)
        d.rounded_rectangle([168, 66, 194, 190], radius=10, fill=color)
    elif name == "prev":
        d.rounded_rectangle([62, 66, 88, 190], radius=10, fill=color)
        d.polygon([(192, 66), (100, 128), (192, 190)], fill=color)
    elif name == "rewind":
        d.polygon([(126, 72), (50, 128), (126, 184)], fill=color)
        d.polygon([(204, 72), (128, 128), (204, 184)], fill=color)
    elif name == "forward":
        d.polygon([(52, 72), (128, 128), (52, 184)], fill=color)
        d.polygon([(130, 72), (206, 128), (130, 184)], fill=color)
    elif name == "volume":
        d.polygon([(52, 102), (96, 102), (142, 64), (142, 192), (96, 154), (52, 154)], fill=color)
        d.arc([132, 82, 190, 174], start=-50, end=50, fill=color, width=14)
        d.arc([148, 56, 224, 200], start=-55, end=55, fill=color, width=14)
    elif name == "mute":
        d.polygon([(48, 102), (92, 102), (138, 64), (138, 192), (92, 154), (48, 154)], fill=color)
        d.line([(164, 98), (212, 158)], fill=color, width=16)
        d.line([(212, 98), (164, 158)], fill=color, width=16)
    elif name == "playlist":
        for y in (74, 122, 170):
            d.rounded_rectangle([54, y, 160, y + 18], radius=9, fill=color)
        d.polygon([(176, 152), (212, 174), (176, 196)], fill=color)
    elif name == "float_window":
        d.rounded_rectangle([46, 56, 182, 166], radius=18, outline=color, width=w)
        d.rounded_rectangle([108, 114, 214, 200], radius=16, fill=(18, 22, 32, 230), outline=color, width=w)
    elif name == "equalizer":
        bars = [(66, 130, 196), (112, 62, 196), (158, 96, 196), (204, 148, 196)]
        for x, y1, y2 in bars:
            d.line([(x, y1), (x, y2)], fill=color, width=14)
            knob_y = y1 + (y2 - y1) // 3
            d.ellipse([x - 20, knob_y - 20, x + 20, knob_y + 20], fill=color)
    elif name == "controls":
        d.rounded_rectangle([48, 62, 208, 194], radius=22, outline=color, width=w)
        d.line([(48, 128), (208, 128)], fill=color, width=10)
        d.ellipse([86, 82, 118, 114], fill=color)
        d.ellipse([138, 142, 170, 174], fill=color)
    elif name == "ai_subs":
        d.rounded_rectangle([44, 64, 212, 186], radius=24, outline=color, width=w)
        d.rounded_rectangle([72, 118, 144, 134], radius=8, fill=color)
        d.rounded_rectangle([72, 148, 176, 164], radius=8, fill=color)
        # AI sparkle star top-right
        sx, sy = 178, 86
        d.polygon([(sx, sy - 26), (sx + 8, sy - 8), (sx + 26, sy), (sx + 8, sy + 8),
                   (sx, sy + 26), (sx - 8, sy + 8), (sx - 26, sy), (sx - 8, sy - 8)], fill=color)
    elif name == "skins":
        d.ellipse([54, 54, 202, 202], outline=color, width=w)
        for ang, r in [(210, 48), (270, 48), (330, 48), (30, 48)]:
            px = C + int(math.cos(math.radians(ang)) * r)
            py = C + int(math.sin(math.radians(ang)) * r)
            d.ellipse([px - 16, py - 16, px + 16, py + 16], fill=color)
    elif name == "shortcuts":
        d.rounded_rectangle([42, 76, 214, 180], radius=20, outline=color, width=w)
        for x in (70, 102, 134, 166):
            d.rounded_rectangle([x, 102, x + 20, 122], radius=5, fill=color)
        d.rounded_rectangle([78, 138, 178, 158], radius=6, fill=color)
    elif name == "settings":
        # Gear
        for i in range(8):
            a = math.radians(i * 45)
            x1 = C + math.cos(a) * 56
            y1 = C + math.sin(a) * 56
            x2 = C + math.cos(a) * 82
            y2 = C + math.sin(a) * 82
            d.line([(x1, y1), (x2, y2)], fill=color, width=26)
        d.ellipse([72, 72, 184, 184], outline=color, width=20)
        d.ellipse([104, 104, 152, 152], fill=(0, 0, 0, 0))
    elif name == "fullscreen":
        pts = [
            [(54, 106), (54, 54), (106, 54)],
            [(150, 54), (202, 54), (202, 106)],
            [(202, 150), (202, 202), (150, 202)],
            [(106, 202), (54, 202), (54, 150)],
        ]
        for p in pts:
            d.line(p, fill=color, width=w, joint="curve")
    elif name == "open_file":
        d.polygon([(46, 86), (102, 86), (122, 108), (210, 108), (210, 192), (46, 192)], outline=color, width=w, fill=(0, 0, 0, 0))
        d.line([(46, 108), (210, 108)], fill=color, width=10)
    elif name == "screenshot":
        d.rounded_rectangle([46, 78, 210, 192], radius=22, outline=color, width=w)
        d.polygon([(94, 78), (110, 54), (146, 54), (162, 78)], outline=color, width=w)
        d.ellipse([94, 102, 162, 170], outline=color, width=w)
    elif name == "loop_ab":
        d.rounded_rectangle([50, 74, 206, 182], radius=44, outline=color, width=w)
        d.polygon([(156, 54), (190, 74), (156, 94)], fill=color)
        d.polygon([(100, 162), (66, 182), (100, 202)], fill=color)
    elif name == "save":
        d.rounded_rectangle([54, 54, 202, 202], radius=20, outline=color, width=w)
        d.rounded_rectangle([88, 54, 168, 108], radius=8, outline=color, width=12)
        d.rounded_rectangle([82, 138, 174, 202], radius=10, outline=color, width=12)
    elif name == "add":
        d.line([(128, 60), (128, 196)], fill=color, width=18)
        d.line([(60, 128), (196, 128)], fill=color, width=18)
    elif name == "trash":
        d.line([(62, 78), (194, 78)], fill=color, width=w)
        d.rounded_rectangle([98, 52, 158, 78], radius=8, outline=color, width=12)
        d.rounded_rectangle([74, 78, 182, 202], radius=16, outline=color, width=w)
        d.line([(110, 108), (110, 174)], fill=color, width=12)
        d.line([(146, 108), (146, 174)], fill=color, width=12)
    elif name == "shuffle":
        d.line([(50, 82), (96, 82), (160, 174), (206, 174)], fill=color, width=14)
        d.line([(50, 174), (96, 174), (160, 82), (206, 82)], fill=color, width=14)
        d.polygon([(192, 62), (222, 82), (192, 102)], fill=color)
        d.polygon([(192, 154), (222, 174), (192, 194)], fill=color)
    elif name == "repeat":
        d.rounded_rectangle([48, 76, 208, 180], radius=36, outline=color, width=w)
        d.polygon([(156, 56), (192, 76), (156, 96)], fill=color)
        d.polygon([(100, 160), (64, 180), (100, 200)], fill=color)
    elif name == "srt_export":
        d.rounded_rectangle([58, 44, 198, 212], radius=20, outline=color, width=w)
        d.rounded_rectangle([84, 96, 172, 114], radius=7, fill=color)
        d.rounded_rectangle([84, 128, 154, 146], radius=7, fill=color)
        d.line([(128, 156), (128, 192)], fill=color, width=12)
    elif name == "close":
        d.line([(72, 72), (184, 184)], fill=color, width=16)
        d.line([(184, 72), (72, 184)], fill=color, width=16)
    elif name == "minimize":
        d.line([(68, 134), (188, 134)], fill=color, width=16)
    elif name == "maximize":
        d.rounded_rectangle([68, 68, 188, 188], radius=16, outline=color, width=15)
    elif name == "pin":
        d.rounded_rectangle([94, 48, 162, 124], radius=14, outline=color, width=w)
        d.line([(74, 124), (182, 124)], fill=color, width=w)
        d.line([(128, 124), (128, 208)], fill=color, width=w)

    return img


def make_button_sprite(name: str, state: str) -> Image.Image:
    base = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(base)

    if state == "normal":
        fg = (228, 236, 246, 245)
        bg = (28, 34, 46, 170)
        border = (76, 194, 255, 48)
        glow_alpha = 0
        scale = 1.0
    elif state == "hover":
        fg = (255, 255, 255, 255)
        bg = (40, 50, 68, 225)
        border = (76, 194, 255, 165)
        glow_alpha = 85
        scale = 1.04
    elif state == "pressed":
        fg = (76, 194, 255, 255)
        bg = (14, 24, 38, 245)
        border = (76, 194, 255, 235)
        glow_alpha = 130
        scale = 0.90
    else:  # active
        fg = (255, 255, 255, 255)
        bg = (0, 120, 212, 235)
        border = (76, 194, 255, 230)
        glow_alpha = 110
        scale = 1.0

    # Ambient outer glow
    if glow_alpha > 0:
        glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        gd = ImageDraw.Draw(glow)
        gd.rounded_rectangle([18, 18, S - 18, S - 18], radius=54, fill=(76, 194, 255, glow_alpha))
        glow = glow.filter(ImageFilter.GaussianBlur(14))
        base = Image.alpha_composite(base, glow)
        d = ImageDraw.Draw(base)

    pad = 22 if state != "pressed" else 30
    d.rounded_rectangle([pad, pad, S - pad, S - pad], radius=48, fill=bg, outline=border, width=6)

    # Top subtle Fluent glass specular highlight
    if state in ("normal", "hover", "active"):
        d.rounded_rectangle([pad + 14, pad + 6, S - pad - 14, pad + 26], radius=10, fill=(255, 255, 255, 28 if state != "hover" else 42))

    glyph = draw_icon_glyph(name, fg)
    g_sz = int(156 * scale)
    glyph_s = glyph.resize((g_sz, g_sz), Image.Resampling.LANCZOS)
    offset = (S - g_sz) // 2 + (3 if state == "pressed" else 0)
    base.alpha_composite(glyph_s, (offset, offset))

    return base.resize((64, 64), Image.Resampling.LANCZOS)


ICONS = [
    "play", "pause", "stop", "prev", "next", "rewind", "forward",
    "volume", "mute", "playlist", "float_window", "equalizer", "controls",
    "ai_subs", "skins", "shortcuts", "settings", "fullscreen", "open_file",
    "screenshot", "loop_ab", "save", "add", "trash", "shuffle", "repeat",
    "srt_export", "close", "minimize", "maximize", "pin",
]


def process_icons():
    for name in ICONS:
        for state in ("normal", "hover", "pressed", "active"):
            img = make_button_sprite(name, state)
            img.save(ICON_DIR / f"{name}_{state}.png", optimize=True)
    # Copy key icons for GitHub Pages interactive mock player
    for name in ("play", "pause", "stop", "prev", "next", "volume", "playlist", "equalizer", "controls", "ai_subs", "skins", "fullscreen", "open_file", "screenshot"):
        for state in ("normal", "hover", "pressed", "active"):
            src = ICON_DIR / f"{name}_{state}.png"
            (DOCS_ASSETS / src.name).write_bytes(src.read_bytes())


SKINS = [
    {
        "id": "windows-fluent",
        "name": "Windows 11 Dark Fluent",
        "description": "Paleta escura oficial estilo Windows 11 com destaque ciano-azul Fluent.",
        "bg": "#0D0F14",
        "surface": "#161922",
        "elevated": "#1F2430",
        "accent": "#4CC2FF",
        "accent_strong": "#0078D4",
        "text": "#F3F6FA",
        "muted": "#98A4B8",
        "border": "#2A3140",
        "subtitle_fg": "#FFFFFF",
        "subtitle_bg": "#000000B0",
    },
    {
        "id": "midnight-obsidian",
        "name": "Midnight Obsidian",
        "description": "Preto profundo para salas escuras e telas OLED com destaque violeta-elétrico.",
        "bg": "#050609",
        "surface": "#0E1016",
        "elevated": "#171A24",
        "accent": "#9D7BFF",
        "accent_strong": "#6D4AFF",
        "text": "#F5F7FC",
        "muted": "#8A92A6",
        "border": "#232836",
        "subtitle_fg": "#FFFFFF",
        "subtitle_bg": "#000000C8",
    },
    {
        "id": "arctic-slate",
        "name": "Arctic Slate",
        "description": "Cinza ardósia moderno com acento esmeralda-gelo para uso diurno.",
        "bg": "#11161C",
        "surface": "#19212A",
        "elevated": "#222D3A",
        "accent": "#3FE0C5",
        "accent_strong": "#0FA38A",
        "text": "#EFF6F8",
        "muted": "#95AAB8",
        "border": "#2D3B4B",
        "subtitle_fg": "#F7FBFC",
        "subtitle_bg": "#0A1218BC",
    },
    {
        "id": "cinema-amber",
        "name": "Cinema Amber",
        "description": "Visual clássico de sala de cinema com tons âmbar quentes.",
        "bg": "#0E0C0B",
        "surface": "#181412",
        "elevated": "#241E1A",
        "accent": "#FFB547",
        "accent_strong": "#D97706",
        "text": "#FAF5EE",
        "muted": "#B4A394",
        "border": "#362C26",
        "subtitle_fg": "#FFE8B8",
        "subtitle_bg": "#000000C0",
    },
]


def hex_rgb(h: str) -> tuple[int, int, int]:
    h = h.lstrip("#")
    return int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)


def process_skins():
    for skin in SKINS:
        (SKIN_DIR / f"{skin['id']}.json").write_text(json.dumps(skin, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        # Generate crisp 360x180 preview card PNG
        img = Image.new("RGB", (360, 180), hex_rgb(skin["bg"]))
        d = ImageDraw.Draw(img)
        # Simulated player frame
        d.rounded_rectangle([14, 14, 246, 136], radius=10, fill=hex_rgb(skin["surface"]), outline=hex_rgb(skin["border"]), width=2)
        d.rounded_rectangle([258, 14, 346, 166], radius=10, fill=hex_rgb(skin["surface"]), outline=hex_rgb(skin["border"]), width=2)
        # Floating subtitle pill
        d.rounded_rectangle([54, 102, 206, 124], radius=6, fill=(0, 0, 0), outline=hex_rgb(skin["accent"]), width=1)
        d.rounded_rectangle([72, 110, 188, 116], radius=3, fill=hex_rgb(skin["subtitle_fg"]))
        # Bottom HUD control bar
        d.rounded_rectangle([14, 144, 246, 166], radius=8, fill=hex_rgb(skin["elevated"]), outline=hex_rgb(skin["border"]), width=1)
        # Seek bar + active accent dot
        d.rounded_rectangle([26, 152, 166, 158], radius=3, fill=hex_rgb(skin["border"]))
        d.rounded_rectangle([26, 152, 110, 158], radius=3, fill=hex_rgb(skin["accent"]))
        d.ellipse([104, 149, 116, 161], fill=hex_rgb(skin["accent_strong"]))
        # Mini play icon
        d.polygon([(186, 149), (196, 155), (186, 161)], fill=hex_rgb(skin["text"]))
        # Playlist items
        for idx in range(5):
            y = 26 + idx * 24
            col = hex_rgb(skin["accent_strong"]) if idx == 1 else hex_rgb(skin["elevated"])
            d.rounded_rectangle([268, y, 336, y + 16], radius=4, fill=col)
        # Play triangle in preview center
        d.polygon([(118, 46), (146, 62), (118, 78)], fill=hex_rgb(skin["accent"]))
        img.save(SKIN_DIR / f"{skin['id']}.png", optimize=True)
        img.save(DOCS_ASSETS / f"skin-{skin['id']}.png", optimize=True)


if __name__ == "__main__":
    process_branding()
    process_icons()
    process_skins()
    print(f"Generated branding, {len(ICONS) * 4} PNG button sprites, and {len(SKINS)} skin previews.")
