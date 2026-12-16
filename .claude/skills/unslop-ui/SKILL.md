---
name: unslop-ui
description: Enforce SteamFreeVault UI craft, token discipline, typography, layout rhythm, and accessibility without generic AI defaults.
license: MIT and CC-BY-4.0
metadata:
  upstream:
    - heydamir/unslop@896748a3220f50b16070b065941d9abba9e9b4f3 (CC-BY-4.0, Damir Sokolovsky)
    - SalvatoreCampagnese/unslop-skill@d16fe29e08bd285d611f7a40138e36bdbe809b68 (MIT)
    - claudiusararu/unslop-ui-skill@f954aaf0d21c47d66bfc318b1aab904cf650c109 (MIT)
---

# SteamFreeVault UI quality rules

Adapted from `heydamir/unslop` (CC-BY-4.0, Damir Sokolovsky, https://x.com/heydamir), `SalvatoreCampagnese/unslop-skill` (MIT), and `claudiusararu/unslop-ui-skill` (MIT).

## Core visual contract

1. Keep `unslop.palette.json` and `unslop.style.json` as the mechanical source of truth.
2. Stay on the 4px spacing grid (`4, 8, 12, 16, 20, 24, 32`).
3. Use three text roles (`--text-primary`, `--text-secondary`, `--text-muted`) and one interactive accent (`--accent`). Semantic colors (`--status-success`, `--status-warning`, `--status-danger`) denote verified claim state, expiring promos, or errors only.
4. Use `tabular-nums` for all prices, percentages, countdowns, and statistics.
5. Keep labels sentence case. Never apply wide letter-spacing (`letter-spacing > 0.04em`) with `uppercase` on sidebar headers or card kickers.
6. Use crisp Lucide line icons at consistent 16px (`1.5` stroke) aligned in a fixed column. Never place emoji inside buttons, headings, or navigation items.
7. Never use `transition: all` or animate layout properties (`width`, `height`, `top`, `left`). Transition only `color`, `background-color`, `border-color`, `opacity`, and `transform` with `cubic-bezier(0.22, 1, 0.36, 1)`. Honor `prefers-reduced-motion: reduce`.
8. Every interactive control must use semantic `<button>` or `<a href>`, show `cursor: pointer`, expose visible `:focus-visible` focus rings (>=3:1 contrast), and provide empty, loading, and error states with a clear cause and next action.
9. Never render invented numbers, mock feeds, or decorative charts.
