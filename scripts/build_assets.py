"""Convert Nano Banana visual assets into repository and Tauri icon targets."""

from pathlib import Path
from PIL import Image, ImageDraw

ARTIFACT_DIR = Path(
    r"C:\Users\Win11 Pro\.gemini\antigravity\brain\efaf8b34-fbe9-4f1b-a247-2afe028a9dc3"
)
ROOT = Path(__file__).resolve().parent.parent

SRC_LOGO = ARTIFACT_DIR / "logo_master_v2_1797436450011.jpg"
SRC_BANNER = ARTIFACT_DIR / "readme_banner_v2_1797436451902.jpg"
SRC_ONBOARDING = ARTIFACT_DIR / "onboarding_backdrop_1797436431595.jpg"
SRC_MENU_BG = ARTIFACT_DIR / "menu_header_bg_1797436429636.jpg"
SRC_EMPTY = ARTIFACT_DIR / "empty_vault_illustration_1797436433499.jpg"


def rounded_icon(img: Image.Image, size: int) -> Image.Image:
    resized = img.convert("RGBA").resize((size, size), Image.Resampling.LANCZOS)
    radius = max(4, round(size * 0.16))
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(resized, (0, 0), mask)
    return out


def main() -> None:
    brand_dir = ROOT / "assets" / "brand"
    ui_dir = ROOT / "assets" / "ui"
    tauri_icons = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
    desktop_assets = ROOT / "apps" / "desktop" / "src" / "assets"
    linux_icons = ROOT / "packaging" / "linux" / "icons"

    for d in (brand_dir, ui_dir, tauri_icons, desktop_assets, linux_icons):
        d.mkdir(parents=True, exist_ok=True)

    logo = Image.open(SRC_LOGO).convert("RGBA")
    logo.resize((1024, 1024), Image.Resampling.LANCZOS).save(
        brand_dir / "logo-master.png", format="PNG", optimize=True
    )
    rounded_icon(logo, 128).save(
        desktop_assets / "logo-mark.png", format="PNG", optimize=True
    )

    # Tauri v2 desktop icon matrix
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

    banner = Image.open(SRC_BANNER).convert("RGB")
    banner.resize((1600, 900), Image.Resampling.LANCZOS).save(
        brand_dir / "readme-banner.png", format="PNG", optimize=True
    )

    onboarding = Image.open(SRC_ONBOARDING).convert("RGB").resize(
        (1280, 720), Image.Resampling.LANCZOS
    )
    onboarding.save(ui_dir / "onboarding-backdrop.png", format="PNG", optimize=True)
    onboarding.save(desktop_assets / "onboarding-backdrop.webp", format="WEBP", quality=86)

    menu_raw = Image.open(SRC_MENU_BG).convert("RGB")
    w, h = menu_raw.size
    crop_h = round(w * 0.30)
    top = max(0, (h - crop_h) // 2)
    menu_crop = menu_raw.crop((0, top, w, top + crop_h)).resize(
        (1440, 432), Image.Resampling.LANCZOS
    )
    menu_crop.save(ui_dir / "menu-header-bg.png", format="PNG", optimize=True)
    menu_crop.save(desktop_assets / "menu-header-bg.webp", format="WEBP", quality=86)

    empty_img = Image.open(SRC_EMPTY).convert("RGB").resize(
        (512, 512), Image.Resampling.LANCZOS
    )
    empty_img.save(ui_dir / "empty-vault-illustration.png", format="PNG", optimize=True)
    empty_img.save(desktop_assets / "empty-vault-illustration.webp", format="WEBP", quality=88)

    print("Assets and Tauri icons generated cleanly.")


if __name__ == "__main__":
    main()
