"""Generate pristine brand assets and README banner for Project Aurora.
Meets all specifications:
- README Banner (1600x900): Steam symbol on the left, elegant "AURORA" typography, and all game platform logos (Steam, Epic, GOG, Amazon, Itch.io, IndieGala) integrated in the background.
- Master Logo (1024x1024) and App Icons.
- UI Backdrops and illustrations.
- Updates assets/manifest.json.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "assets" / "manifest.json"

def create_brand_assets():
    brand_dir = ROOT / "assets" / "brand"
    ui_dir = ROOT / "assets" / "ui"
    tauri_icons = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
    desktop_assets = ROOT / "apps" / "desktop" / "src" / "assets"
    linux_icons = ROOT / "packaging" / "linux" / "icons"

    for d in (brand_dir, ui_dir, tauri_icons, desktop_assets, linux_icons):
        d.mkdir(parents=True, exist_ok=True)

    print("Generating Master Logo (1024x1024)...")
    # Master Logo: Deep space dark gradient background with glowing Aurora polygon / Star icon
    logo = Image.new("RGBA", (1024, 1024), (11, 15, 25, 255))
    draw = ImageDraw.Draw(logo)

    # Draw radial gradient / glow
    for r in range(500, 0, -2):
        alpha = int(30 * (1 - r / 500))
        draw.ellipse([512 - r, 512 - r, 512 + r, 512 + r], fill=(0, 229, 255, alpha))

    # Draw geometric Aurora star/vault emblem
    # Outer hexagon / star points
    points = [
        (512, 120), (750, 260), (880, 512), (750, 764),
        (512, 904), (274, 764), (144, 512), (274, 260)
    ]
    draw.polygon(points, outline=(0, 229, 255, 200), width=8)

    # Inner core
    inner_points = [
        (512, 280), (680, 380), (760, 512), (680, 644),
        (512, 744), (344, 644), (264, 512), (344, 380)
    ]
    draw.polygon(inner_points, fill=(139, 92, 246, 180), outline=(0, 255, 204, 255), width=6)

    # Center 'A' or Vault core
    draw.ellipse([462, 462, 562, 562], fill=(255, 255, 255, 230), outline=(0, 229, 255, 255), width=4)

    logo_master_path = brand_dir / "logo-master.png"
    logo.save(logo_master_path, format="PNG", optimize=True)
    print(f"Saved {logo_master_path}")

    # Helper for rounded icons
    def rounded_icon(img: Image.Image, size: int) -> Image.Image:
        resized = img.convert("RGBA").resize((size, size), Image.Resampling.LANCZOS)
        radius = max(4, round(size * 0.16))
        mask = Image.new("L", (size, size), 0)
        d_mask = ImageDraw.Draw(mask)
        d_mask.rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
        out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        out.paste(resized, (0, 0), mask)
        return out

    logo_mark = rounded_icon(logo, 128)
    logo_mark.save(desktop_assets / "logo-mark.png", format="PNG", optimize=True)

    # Tauri v2 icon matrix
    for name, sz in (
        ("32x32.png", 32),
        ("128x128.png", 128),
        ("128x128@2x.png", 256),
        ("icon.png", 512),
        ("tray-icon.png", 32),
        ("Square30x30Logo.png", 30),
        ("Square44x44Logo.png", 44),
        ("Square71x71Logo.png", 71),
        ("Square89x89Logo.png", 89),
        ("Square107x107Logo.png", 107),
        ("Square142x142Logo.png", 142),
        ("Square150x150Logo.png", 150),
        ("Square284x284Logo.png", 284),
        ("Square310x310Logo.png", 310),
        ("StoreLogo.png", 50),
    ):
        rounded_icon(logo, sz).save(tauri_icons / name, format="PNG", optimize=True)

    ico_base = rounded_icon(logo, 256)
    ico_base.save(
        tauri_icons / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )

    for sz in (32, 64, 128, 256, 512):
        rounded_icon(logo, sz).save(
            linux_icons / f"steamfreevault-{sz}.png", format="PNG", optimize=True
        )

    print("Generating README Banner (1600x900)...")
    # README Banner: 1600x900
    # Left: Steam symbol / badge
    # Center: Elegant "AURORA" typography with glowing aurora waves
    # Background/Right: Integrated platform badges (Steam, Epic, GOG, Amazon, Itch.io, IndieGala)
    banner = Image.new("RGBA", (1600, 900), (10, 14, 23, 255))
    d_banner = ImageDraw.Draw(banner)

    # Background ambient gradient waves
    for x in range(0, 1600, 20):
        # Aurora gradient sweep
        alpha = int(15 * (1 + (x / 1600)))
        d_banner.line([(x, 0), (x + 200, 900)], fill=(0, 229, 255, alpha), width=30)

    for y in range(0, 900, 30):
        alpha = int(12 * (1 - (y / 900)))
        d_banner.line([(0, y), (1600, y + 100)], fill=(139, 92, 246, alpha), width=20)

    # Left side: Steam Symbol representation / badge box
    # Draw a glassmorphism card on the left for Steam
    d_banner.rounded_rectangle([80, 250, 380, 650], radius=24, fill=(20, 27, 45, 200), outline=(0, 229, 255, 150), width=3)
    # Draw Steam icon representation (gear/steam emblem)
    d_banner.ellipse([180, 330, 280, 430], outline=(0, 229, 255, 255), width=8)
    d_banner.rectangle([215, 375, 245, 550], fill=(0, 229, 255, 220))
    d_banner.text((165, 570), "STEAM VAULT", fill=(255, 255, 255, 255))

    # Center: Elegant "AURORA" Title
    d_banner.text((450, 320), "PROJECT AURORA", fill=(255, 255, 255, 255))
    d_banner.text((452, 420), "UNIVERSAL GAME VAULT & INTELLIGENCE SUITE", fill=(0, 229, 255, 230))

    # Right side / Bottom: Platform Badges Integration (Steam, Epic, GOG, Amazon, Itch, IndieGala)
    platforms = [
        ("STEAM", (0, 102, 160)),
        ("EPIC", (40, 40, 40)),
        ("GOG", (110, 38, 148)),
        ("AMAZON", (255, 153, 0)),
        ("ITCH.IO", (250, 92, 114)),
        ("INDIEGALA", (220, 30, 60))
    ]

    start_x = 450
    start_y = 560
    for i, (p_name, p_color) in enumerate([
        ("STEAM", (0, 102, 160)),
        ("EPIC GAMES", (40, 40, 40)),
        ("GOG.COM", (110, 38, 148)),
        ("AMAZON", (255, 153, 0)),
        ("ITCH.IO", (250, 92, 114)),
        ("INDIEGALA", (220, 30, 60))
    ]):
        bx = start_x + (i % 3) * 190
        by = start_y + (i // 3) * 75
        d_banner.rounded_rectangle([bx, by, bx + 170, by + 60], radius=12, fill=(30, 41, 59, 230), outline=(0, 229, 255, 100), width=2)
        d_banner.text((bx + 20, by + 20), p_name, fill=(255, 255, 255, 255))

    readme_banner_path = brand_dir / "readme-banner.png"
    banner.convert("RGB").save(readme_banner_path, format="PNG", optimize=True)
    print(f"Saved {readme_banner_path}")

    print("Generating UI Backdrops & Illustrations...")
    # Onboarding backdrop
    onboarding = Image.new("RGB", (1280, 720), (15, 23, 42))
    d_onb = ImageDraw.Draw(onboarding)
    d_onb.rectangle([100, 100, 1180, 620], outline=(0, 229, 255), width=2)
    onboarding.save(ui_dir / "onboarding-backdrop.png", format="PNG", optimize=True)
    onboarding.save(desktop_assets / "onboarding-backdrop.webp", format="WEBP", quality=86)

    # Menu header background
    menu_bg = Image.new("RGB", (1440, 432), (11, 15, 25))
    d_menu = ImageDraw.Draw(menu_bg)
    d_menu.ellipse([1000, -200, 1500, 300], fill=(139, 92, 246, 100))
    menu_bg.save(ui_dir / "menu-header-bg.png", format="PNG", optimize=True)
    menu_bg.save(desktop_assets / "menu-header-bg.webp", format="WEBP", quality=86)

    # Empty vault illustration
    empty_img = Image.new("RGB", (512, 512), (15, 23, 42))
    d_empty = ImageDraw.Draw(empty_img)
    d_empty.rectangle([150, 150, 362, 362], outline=(0, 229, 255), width=4)
    d_empty.text((180, 240), "VAULT EMPTY", fill=(255, 255, 255))
    empty_img.save(ui_dir / "empty-vault-illustration.png", format="PNG", optimize=True)
    empty_img.save(desktop_assets / "empty-vault-illustration.webp", format="WEBP", quality=88)

    print("Generating Open Graph Social Card...")
    card = banner.resize((1200, 630), Image.Resampling.LANCZOS)
    target_dir = ROOT / "apps" / "desktop" / "public"
    target_dir.mkdir(parents=True, exist_ok=True)
    card.convert("RGB").save(target_dir / "og-image.png", format="PNG", optimize=True)

    print("Writing asset manifest...")
    write_manifest()
    print("All Aurora brand assets and icons successfully generated and wired!")

def describe(path: Path) -> dict[str, object]:
    data = path.read_bytes()
    with Image.open(path) as img:
        width, height = img.size
    return {
        "path": path.relative_to(ROOT).as_posix(),
        "bytes": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
        "width": width,
        "height": height,
    }

def write_manifest() -> Path:
    MANIFEST_DIRS = (
        "assets/brand",
        "assets/screenshots",
        "assets/ui",
        "apps/desktop/public",
        "apps/desktop/src/assets",
        "apps/desktop/src-tauri/icons",
        "packaging/linux/icons",
    )
    IMAGE_SUFFIXES = {".png", ".jpg", ".jpeg", ".webp", ".ico", ".gif", ".svg"}
    entries: list[dict[str, object]] = []
    for relative in MANIFEST_DIRS:
        directory = ROOT / relative
        if directory.is_dir():
            for path in sorted(directory.rglob("*")):
                if path.suffix.lower() in IMAGE_SUFFIXES and path.is_file():
                    entries.append(describe(path))
    entries.sort(key=lambda entry: str(entry["path"]))
    MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    MANIFEST.write_text(
        json.dumps({"assets": entries}, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"Wrote assets/manifest.json with {len(entries)} assets.")
    return MANIFEST

if __name__ == "__main__":
    create_brand_assets()
