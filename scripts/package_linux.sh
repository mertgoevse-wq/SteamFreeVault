#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

VERSION=""
ARCH=""
OUTPUT_DIR="${REPO_ROOT}/dist/linux"
SKIP_BUILD=0
CLI_ONLY=0
REQUIRE_BUNDLES=0

usage() {
  cat <<'EOF'
Usage: package_linux.sh [options]
  --version <ver>       Package version (defaults to Cargo.toml workspace version)
  --arch <arch>         Target architecture label (x86_64 or arm64; auto-detected)
  --output-dir <dir>    Destination directory (default: dist/linux)
  --skip-build          Package existing release artifacts without building
  --cli-only            Package only SteamFreeVault-CLI-Linux-<arch>.tar.gz
  --require-bundles     Fail if .AppImage, .deb, or .rpm is missing
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      VERSION="${2:-}"
      shift 2
      ;;
    --arch)
      ARCH="${2:-}"
      shift 2
      ;;
    --output-dir)
      OUTPUT_DIR="${2:-}"
      shift 2
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    --cli-only)
      CLI_ONLY=1
      shift
      ;;
    --require-bundles)
      REQUIRE_BUNDLES=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ -z "${VERSION}" ]]; then
  VERSION="$(awk '
    /^\[workspace\.package\]/ { in_ws=1; next }
    /^\[/ { in_ws=0 }
    in_ws && /^[[:space:]]*version[[:space:]]*=/ {
      gsub(/"/, "", $3)
      print $3
      exit
    }
  ' "${REPO_ROOT}/Cargo.toml")"
fi
VERSION="${VERSION#v}"
if [[ -z "${VERSION}" ]]; then
  echo "Failed to determine version from Cargo.toml" >&2
  exit 1
fi

if [[ -z "${ARCH}" ]]; then
  UNAME_ARCH="$(uname -m)"
  case "${UNAME_ARCH}" in
    x86_64|amd64)
      ARCH="x86_64"
      ;;
    aarch64|arm64)
      ARCH="arm64"
      ;;
    *)
      ARCH="${UNAME_ARCH}"
      ;;
  esac
fi

case "${ARCH}" in
  x86_64)
    DEB_ARCH="amd64"
    RPM_ARCH="x86_64"
    APPIMAGE_ARCH="x86_64"
    ;;
  arm64|aarch64)
    ARCH="arm64"
    DEB_ARCH="arm64"
    RPM_ARCH="aarch64"
    APPIMAGE_ARCH="aarch64"
    ;;
  *)
    DEB_ARCH="${ARCH}"
    RPM_ARCH="${ARCH}"
    APPIMAGE_ARCH="${ARCH}"
    ;;
esac

mkdir -p "${OUTPUT_DIR}"

if [[ "${SKIP_BUILD}" -eq 0 ]]; then
  pushd "${REPO_ROOT}" >/dev/null
  echo "Building release CLI binary (steamfreevault)..."
  cargo build --release --bin steamfreevault
  if [[ "${CLI_ONLY}" -eq 0 ]]; then
    echo "Building Tauri desktop application and Linux bundles..."
    pnpm --dir apps/desktop tauri build
  fi
  popd >/dev/null
fi

TARGET_ROOTS=()
if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
  TARGET_ROOTS+=("${CARGO_TARGET_DIR}")
fi
TARGET_ROOTS+=("${REPO_ROOT}/apps/desktop/src-tauri/target" "${REPO_ROOT}/target")

find_first_file() {
  local pattern="$1"
  shift
  local dir
  for dir in "$@"; do
    if [[ -d "${dir}" ]]; then
      local found
      found="$(find "${dir}" -maxdepth 3 -type f -name "${pattern}" 2>/dev/null | head -n 1 || true)"
      if [[ -n "${found}" ]]; then
        echo "${found}"
        return 0
      fi
    fi
  done
  return 1
}

CLI_SEARCH_DIRS=()
BUNDLE_SEARCH_DIRS=()
for root in "${TARGET_ROOTS[@]}"; do
  CLI_SEARCH_DIRS+=("${root}/release" "${root}/x86_64-unknown-linux-gnu/release" "${root}/aarch64-unknown-linux-gnu/release")
  BUNDLE_SEARCH_DIRS+=("${root}/release/bundle" "${root}/x86_64-unknown-linux-gnu/release/bundle" "${root}/aarch64-unknown-linux-gnu/release/bundle")
done

CLI_BIN="$(find_first_file "steamfreevault" "${CLI_SEARCH_DIRS[@]}" || true)"
if [[ -z "${CLI_BIN}" || ! -f "${CLI_BIN}" ]]; then
  echo "Error: compiled release binary 'steamfreevault' not found." >&2
  exit 1
fi

STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "${STAGE_DIR}"' EXIT

CLI_STAGE="${STAGE_DIR}/cli"
mkdir -p "${CLI_STAGE}/systemd"
cp "${CLI_BIN}" "${CLI_STAGE}/steamfreevault"
chmod 0755 "${CLI_STAGE}/steamfreevault"
cp "${REPO_ROOT}/packaging/systemd/steamfreevault.service" "${CLI_STAGE}/systemd/steamfreevault.service"
cp "${REPO_ROOT}/packaging/systemd/steamfreevault.timer" "${CLI_STAGE}/systemd/steamfreevault.timer"
cp "${REPO_ROOT}/LICENSE" "${CLI_STAGE}/LICENSE"
cp "${REPO_ROOT}/docs/THIRD_PARTY_NOTICES.md" "${CLI_STAGE}/THIRD_PARTY_NOTICES.md"

CLI_TARBALL="${OUTPUT_DIR}/SteamFreeVault-CLI-Linux-${ARCH}.tar.gz"
tar -C "${CLI_STAGE}" -czf "${CLI_TARBALL}" .
echo "Packaged CLI tarball: ${CLI_TARBALL}"

copy_with_optional_sig() {
  local src="$1"
  local dst="$2"
  cp "${src}" "${dst}"
  if [[ -f "${src}.sig" ]]; then
    cp "${src}.sig" "${dst}.sig"
    echo "Copied signature: ${dst}.sig"
  fi
}

APPIMAGE_COPIED=0
DEB_COPIED=0
RPM_COPIED=0

if [[ "${CLI_ONLY}" -eq 0 ]]; then
  for bdir in "${BUNDLE_SEARCH_DIRS[@]}"; do
    if [[ ! -d "${bdir}" ]]; then
      continue
    fi

    if [[ "${APPIMAGE_COPIED}" -eq 0 && -d "${bdir}/appimage" ]]; then
      appimage_src="$(find "${bdir}/appimage" -maxdepth 1 -type f -name "*.AppImage" | head -n 1 || true)"
      if [[ -n "${appimage_src}" ]]; then
        appimage_dst="${OUTPUT_DIR}/SteamFreeVault-${VERSION}-Linux-${APPIMAGE_ARCH}.AppImage"
        copy_with_optional_sig "${appimage_src}" "${appimage_dst}"
        chmod 0755 "${appimage_dst}"
        APPIMAGE_COPIED=1
        echo "Normalized AppImage: ${appimage_dst}"
      fi
      appimage_tar="$(find "${bdir}/appimage" -maxdepth 1 -type f -name "*.AppImage.tar.gz" | head -n 1 || true)"
      if [[ -n "${appimage_tar}" ]]; then
        appimage_tar_dst="${OUTPUT_DIR}/SteamFreeVault-${VERSION}-Linux-${APPIMAGE_ARCH}.AppImage.tar.gz"
        copy_with_optional_sig "${appimage_tar}" "${appimage_tar_dst}"
      fi
    fi

    if [[ "${DEB_COPIED}" -eq 0 && -d "${bdir}/deb" ]]; then
      deb_src="$(find "${bdir}/deb" -maxdepth 1 -type f -name "*.deb" | head -n 1 || true)"
      if [[ -n "${deb_src}" ]]; then
        deb_dst="${OUTPUT_DIR}/SteamFreeVault-${VERSION}-Linux-${DEB_ARCH}.deb"
        copy_with_optional_sig "${deb_src}" "${deb_dst}"
        DEB_COPIED=1
        echo "Normalized deb package: ${deb_dst}"
      fi
    fi

    if [[ "${RPM_COPIED}" -eq 0 && -d "${bdir}/rpm" ]]; then
      rpm_src="$(find "${bdir}/rpm" -maxdepth 1 -type f -name "*.rpm" | head -n 1 || true)"
      if [[ -n "${rpm_src}" ]]; then
        rpm_dst="${OUTPUT_DIR}/SteamFreeVault-${VERSION}-Linux-${RPM_ARCH}.rpm"
        copy_with_optional_sig "${rpm_src}" "${rpm_dst}"
        RPM_COPIED=1
        echo "Normalized rpm package: ${rpm_dst}"
      fi
    fi
  done

  if [[ "${REQUIRE_BUNDLES}" -eq 1 ]]; then
    if [[ "${APPIMAGE_COPIED}" -eq 0 || "${DEB_COPIED}" -eq 0 || "${RPM_COPIED}" -eq 0 ]]; then
      echo "Error: missing required Linux bundles (AppImage=${APPIMAGE_COPIED}, deb=${DEB_COPIED}, rpm=${RPM_COPIED})." >&2
      exit 1
    fi
  fi
fi

echo "Linux packaging artifacts in ${OUTPUT_DIR}:"
ls -lh "${OUTPUT_DIR}"
