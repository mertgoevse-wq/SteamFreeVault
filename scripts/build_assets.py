"""Convert the original artwork into repository and Tauri icon targets.

Three modes:

``python scripts/build_assets.py``
    Re-encode everything from the source artwork. The sources are large and
    machine-specific, so they are not committed; point ``SFV_ASSET_SOURCE_DIR``
    at the directory that holds them. This mode is the only one that needs the
    sources.

``python scripts/build_assets.py --social-card``
    Derive ``apps/desktop/public/og-image.png`` from the committed banner. Needs
    no sources, so a fresh clone can rebuild the social card.

``python scripts/build_assets.py --report``
    Rewrite ``assets/manifest.json`` from the files already on disk. Needs no
    sources. ``tools/asset-check.mjs`` reads the manifest to prove that no
    committed image has drifted from its recorded size and checksum.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "assets" / "manifest.json"

# Directories whose images ship with the repository or the installers.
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

SOURCE_PATTERNS = {
    "logo": ("logo_master*.jpg", "logo_master*.png", "logo-master*.jpg", "logo-master*.png"),
    "banner": ("readme_banner*.jpg", "readme_banner*.png", "readme-banner*.jpg", "readme-banner*.png"),
    "onboarding": (
        "onboarding_backdrop*.jpg",
        "onboarding_backdrop*.png",
        "onboarding-backdrop*.jpg",
        "onboarding-backdrop*.png",
    ),
    "menu": (
        "menu_header_bg*.jpg",
        "menu_header_bg*.png",
        "menu-header-bg*.jpg",
        "menu-header-bg*.png",
    ),
    "empty": (
        "empty_vault_illustration*.jpg",
        "empty_vault_illustration*.png",
        "empty-vault-illustration*.jpg",
        "empty-vault-illustration*.png",
    ),
    "website_hero": (
        "website_hero*.jpg",
        "website_hero*.png",
        "website-hero*.jpg",
        "website-hero*.png",
    ),
}


def source_dir() -> Path | None:
    """The directory holding the source artwork, from ``SFV_ASSET_SOURCE_DIR``."""
    raw = os.environ.get("SFV_ASSET_SOURCE_DIR", "").strip()
    return Path(raw) if raw else None


def find_source(directory: Path, patterns: tuple[str, ...]) -> Path | None:
    matches: list[Path] = []
    for pattern in patterns:
        matches.extend(p for p in directory.glob(pattern) if p.is_file())
    if not matches:
        return None
    matches.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    return matches[0]


def require_sources() -> dict[str, Path]:
    directory = source_dir()
    if directory is None:
        raise SystemExit(
            "SFV_ASSET_SOURCE_DIR is not set. The source artwork is not committed.\n"
            "Point SFV_ASSET_SOURCE_DIR at the directory holding the original master images,\n"
            "or run --report / --social-card, which work from the committed images."
        )
    resolved: dict[str, Path] = {}
    missing: list[str] = []
    for key, patterns in SOURCE_PATTERNS.items():
        found = find_source(directory, patterns)
        if found is None:
            if key in ("empty", "website_hero"):
                continue
            missing.append(key)
        else:
            resolved[key] = found
    if missing:
        raise SystemExit(
            f"{directory} is missing required master source(s): " + ", ".join(sorted(missing))
        )
    return resolved


def rounded_icon(img: Image.Image, size: int) -> Image.Image:
    resized = img.convert("RGBA").resize((size, size), Image.Resampling.LANCZOS)
    radius = max(4, round(size * 0.16))
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(resized, (0, 0), mask)
    return out


def write_social_card() -> Path:
    """Cut the 1200x630 Open Graph card out of the committed README banner."""
    banner_path = ROOT / "assets" / "brand" / "readme-banner.png"
    if not banner_path.is_file():
        raise SystemExit(f"{banner_path} is missing; run the full build first.")
    target_dir = ROOT / "apps" / "desktop" / "public"
    target_dir.mkdir(parents=True, exist_ok=True)
    target = target_dir / "og-image.png"

    banner = Image.open(banner_path).convert("RGB")
    width, height = banner.size
    crop_height = round(width * 630 / 1200)
    top = max(0, (height - crop_height) // 2)
    card = banner.crop((0, top, width, top + crop_height)).resize(
        (1200, 630), Image.Resampling.LANCZOS
    )
    card.save(target, format="PNG", optimize=True)
    print(f"Wrote {target.relative_to(ROOT)}")
    return target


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
    entries: list[dict[str, object]] = []
    for relative in MANIFEST_DIRS:
        directory = ROOT / relative
        if not directory.is_dir():
            raise SystemExit(f"{relative} is missing; the tree is incomplete.")
        for path in sorted(directory.rglob("*")):
            if path.suffix.lower() in IMAGE_SUFFIXES and path.is_file():
                entries.append(describe(path))
    if not entries:
        raise SystemExit("No images found; refusing to write an empty manifest.")
    entries.sort(key=lambda entry: str(entry["path"]))
    MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    MANIFEST.write_text(
        json.dumps({"assets": entries}, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"Wrote assets/manifest.json with {len(entries)} assets.")
    return MANIFEST


def encode() -> None:
    sources = require_sources()

    brand_dir = ROOT / "assets" / "brand"
    ui_dir = ROOT / "assets" / "ui"
    tauri_icons = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
    desktop_assets = ROOT / "apps" / "desktop" / "src" / "assets"
    linux_icons = ROOT / "packaging" / "linux" / "icons"

    for d in (brand_dir, ui_dir, tauri_icons, desktop_assets, linux_icons):
        d.mkdir(parents=True, exist_ok=True)

    logo = Image.open(sources["logo"]).convert("RGBA")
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

    banner = Image.open(sources["banner"]).convert("RGB")
    banner.resize((1600, 900), Image.Resampling.LANCZOS).save(
        brand_dir / "readme-banner.png", format="PNG", optimize=True
    )
    banner.resize((1600, 900), Image.Resampling.LANCZOS).save(
        brand_dir / "readme-banner.webp", format="WEBP", quality=88
    )

    if "website_hero" in sources:
        hero = Image.open(sources["website_hero"]).convert("RGB")
        hero.resize((1600, 900), Image.Resampling.LANCZOS).save(
            brand_dir / "website-hero.png", format="PNG", optimize=True
        )
        hero.resize((1600, 900), Image.Resampling.LANCZOS).save(
            brand_dir / "website-hero.webp", format="WEBP", quality=88
        )

    onboarding = Image.open(sources["onboarding"]).convert("RGB").resize(
        (1280, 720), Image.Resampling.LANCZOS
    )
    onboarding.save(ui_dir / "onboarding-backdrop.png", format="PNG", optimize=True)
    onboarding.save(desktop_assets / "onboarding-backdrop.webp", format="WEBP", quality=86)

    menu_raw = Image.open(sources["menu"]).convert("RGB")
    w, h = menu_raw.size
    crop_h = round(w * 0.30)
    top = max(0, (h - crop_h) // 2)
    menu_crop = menu_raw.crop((0, top, w, top + crop_h)).resize(
        (1440, 432), Image.Resampling.LANCZOS
    )
    menu_crop.save(ui_dir / "menu-header-bg.png", format="PNG", optimize=True)
    menu_crop.save(desktop_assets / "menu-header-bg.webp", format="WEBP", quality=86)

    if "empty" in sources:
        empty_img = Image.open(sources["empty"]).convert("RGB").resize(
            (512, 512), Image.Resampling.LANCZOS
        )
        empty_img.save(ui_dir / "empty-vault-illustration.png", format="PNG", optimize=True)
        empty_img.save(desktop_assets / "empty-vault-illustration.webp", format="WEBP", quality=88)
    elif "website_hero" in sources:
        # Derive a clean centered 1:1 vault doorway illustration instead of overwriting with a primitive placeholder.
        hero_src = Image.open(sources["website_hero"]).convert("RGB")
        hw, hh = hero_src.size
        side = min(hw, hh)
        left = (hw - side) // 2
        upper = (hh - side) // 2
        cropped = hero_src.crop((left, upper, left + side, upper + side)).resize(
            (512, 512), Image.Resampling.LANCZOS
        )
        cropped.save(ui_dir / "empty-vault-illustration.png", format="PNG", optimize=True)
        cropped.save(desktop_assets / "empty-vault-illustration.webp", format="WEBP", quality=88)

    write_social_card()
    write_manifest()
    print("Assets and Tauri icons generated cleanly.")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--report",
        action="store_true",
        help="rewrite assets/manifest.json from the committed images",
    )
    mode.add_argument(
        "--social-card",
        action="store_true",
        help="rebuild the Open Graph card from the committed banner",
    )
    args = parser.parse_args()

    if args.report:
        write_manifest()
    elif args.social_card:
        write_social_card()
        write_manifest()
    else:
        encode()


if __name__ == "__main__":
    main()
