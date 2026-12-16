# Third-party notices and skill provenance

SteamFreeVault is licensed under the MIT License ([LICENSE](../LICENSE)).

## Development anti-slop skill sources (not bundled in runtime binaries)

The following open-source repositories were audited on 2026-12-16 and integrated into project-local development guidelines under `.claude/skills/` with conflicts resolved and zero third-party executable hooks installed:

| Repository | Author / Org | License | Pinned Commit SHA | Local integration |
|---|---|---|---|---|
| `heydamir/unslop` | Damir Sokolovsky (`@heydamir`) | CC-BY-4.0 | `896748a3220f50b16070b065941d9abba9e9b4f3` | `.claude/skills/unslop-ui/SKILL.md` (credit retained per CC-BY-4.0) |
| `0design/unslop-skill` | Oleg Kukharuk | MIT (scripts/skill), CC-BY-4.0 (canon) | `12a35cc5f003ec08dcb6dd828ed0d059904902cd` | `.claude/skills/unslop-audit/SKILL.md` |
| `SalvatoreCampagnese/unslop-skill` | Salvatore Campagnese | MIT | `d16fe29e08bd285d611f7a40138e36bdbe809b68` | `.claude/skills/unslop-ui/SKILL.md`, `.claude/skills/unslop-audit/SKILL.md` |
| `claudiusararu/unslop-ui-skill` | Claudiu Sararu | MIT | `f954aaf0d21c47d66bfc318b1aab904cf650c109` | `.claude/skills/unslop-ui/SKILL.md` |
| `boudra/unslop` | boudra | MIT | `662ece848dcadf94c4dd0b7d59bbab4ad1fb3950` | `.claude/skills/unslop-code/SKILL.md` |
| `nattergabriel/unslop` | nattergabriel | MIT | `d3af98136e7d48dbaf0e14b69bd966f06c8f07c1` | `.claude/skills/unslop-code/SKILL.md`, `.claude/skills/unslop-docs/SKILL.md` |
| `LeonardNJU/code-humanizer` | LeonardNJU | MIT | `8ffe07b2f1301f4285c9ccaed387bd203ff6ef4c` | `.claude/skills/unslop-code/SKILL.md` |
| `blader/humanizer` | Siqi Chen (`blader`) | MIT | `a7d8ee075f06e624024beac0d4485b179a5e16ab` | `.claude/skills/unslop-docs/SKILL.md` |

## Runtime frameworks and data attributions

- **Tauri v2 & Official Plugins** (`tauri-apps/tauri`, `tauri-apps/plugins-workspace`): Apache-2.0 / MIT.
- **Lucide Icons** (`lucide-react`): ISC License.
- **GamerPower API**: Free public giveaway feed; active link attribution to `https://www.gamerpower.com` is displayed in the desktop UI, CLI output, and documentation.
- **Visual Assets**: Generated for SteamFreeVault via Nano Banana (`image-generator`) and packaged in `assets/brand/` and `assets/ui/`.
