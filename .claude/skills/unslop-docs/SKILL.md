---
name: unslop-docs
description: Keep documentation, UI microcopy, and commit messages direct, concrete, and free of AI writing tells.
license: MIT
metadata:
  upstream:
    - nattergabriel/unslop@d3af98136e7d48dbaf0e14b69bd966f06c8f07c1 (MIT)
    - blader/humanizer@a7d8ee075f06e624024beac0d4485b179a5e16ab (MIT)
---

# SteamFreeVault prose, copy, and commit rules

Adapted from `nattergabriel/unslop` (MIT) and `blader/humanizer` (MIT).

## Documentation and copy standards

1. Zero em-dashes (`—`) or spaced en-dashes used as clause punctuation; restructure into commas, colons, parentheses, or separate sentences.
2. Straight quotes (`"` and `'`) only.
3. Sentence case for headings, labels, navigation items, and table columns.
4. No bold-label bullet soup (`**Feature:** explanation`). Write plain bullets or short paragraphs.
5. Never use hype filler (`seamless`, `robust`, `comprehensive`, `leverage`, `supercharge`, `unlock`, `cutting-edge`, `revolutionary`, `next-generation`, `serves as`, `stands as a testament`).
6. State verifiable facts, exact CLI commands, real file paths, and measured metrics only.
7. Conventional Commits (`<type>(<scope>): <imperative summary>`), subject 50 chars target (72 hard cap), no trailing period, never starting with `This commit...`.
