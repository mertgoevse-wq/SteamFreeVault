# External blockers and honest release limits

Last updated: `2026-12-18` (`v2.0.0-beta.1`)

## External signing and distribution blockers

1. Windows code signing certificate:
   No Windows Authenticode / EV signing certificate is configured in this workspace or GitHub Actions secrets. Unsigned NSIS/MSI bundles trigger Microsoft Defender SmartScreen warnings on end-user machines.

2. macOS Apple Developer ID and notarization:
   No paid Apple Developer Program account or notarization credentials (`APPLE_CERTIFICATE`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) are configured. macOS CI build verification runs on `macos-latest`, while signed/notarized `.dmg` publication remains blocked on credentials.

3. Tauri updater signing key:
   `TAURI_SIGNING_PRIVATE_KEY` is not yet configured in GitHub Secrets. `.github/workflows/release.yml` handles this transparently by building unsigned bundles with `createUpdaterArtifacts: false` until signing keys are provisioned.

4. Public GitHub Release publication and video hosting:
   The local workspace has verified builds, checksums, and a locally rendered 45-second BRAG video (`brag-output/composition/out/brag-video.mp4`, 3.23 MB, gitignored to keep Git history slim). Pushing branches, tagging `v2.0.0-beta.1`, uploading release binaries + `SHA256SUMS.txt` + `brag-video.mp4` to GitHub Releases, and enabling GitHub Pages require explicit remote push authorization.

5. Store platform API constraints (permanent, not bugs):
   - Steam, Epic Games Store, GOG, Amazon Prime Gaming, itch.io, and IndieGala provide no authorized third-party auto-claim API (`AUTO_CLAIM_UNSUPPORTED`).
   - Amazon Prime Gaming provides no unauthenticated public JSON offer catalog.
   - `RUSTSEC-2026-0543` (`chrono` informational-unmaintained advisory) remains documented in `deny.toml` pending future migration to `jiff`/`time`.
