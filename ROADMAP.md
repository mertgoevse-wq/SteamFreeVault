# SteamFreeVault roadmap

Target release: `v1.0.0` (Windows x64 + Linux x86_64, ARM64-ready architecture)

## Milestones

- [x] Milestone 0: Environment audit, repository bootstrap, GitHub remote creation
- [x] Milestone 1: Technical research, local anti-slop skill setup, design system, Nano Banana brand assets
- [ ] Milestone 2: Shared Rust core (`sfv-core`) and SQLite storage (`sfv-storage`)
- [ ] Milestone 3: Discovery engine (`sfv-providers`) with GamerPower, Steam Store, ITAD v2, and authorized feeds
- [ ] Milestone 4: Steam OpenID identity, OS credential vault (`sfv-auth`), and Assisted Claim queue (`sfv-claims`)
- [ ] Milestone 5: Tauri v2 + React desktop UI, i18n (EN/DE), 12-step onboarding, visual QA
- [ ] Milestone 6: Background scheduler (`sfv-scheduler`), system tray, autostart, systemd units, native notifications
- [ ] Milestone 7: Headless `steamfreevault` CLI sharing workspace core logic
- [ ] Milestone 8: Windows installer (`Setup.exe`, `.msi`), portable ZIP, CLI ZIP, install/uninstall verification
- [ ] Milestone 9: Linux AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, optional ARM64 build via GitHub Actions
- [ ] Milestone 10: Security audit, threat model, real performance benchmarks, 8-language READMEs, final unslop gates
- [ ] Milestone 11: Public GitHub `v1.0.0` release, SHA256 checksums, SBOM, local `dist/` and Downloads delivery
