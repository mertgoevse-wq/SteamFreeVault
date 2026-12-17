# Brag Plan: SteamFreeVault

## What is this app?
SteamFreeVault is an open-source Rust and Tauri v2 desktop and CLI suite for discovering, tracking and assisted-claiming permanent free-to-keep Steam games and DLCs. Credentials live in the OS keyring, never in plaintext.

## The angle
A cinematic high-tech vault security briefing meets an elite gamer's loot hunter. Fast, secure Rust architecture on a restrained dark interface.

## Hook (first 2-3 seconds)
Screen pulses with dark cyber-vault aesthetic. Big terminal-style type slams in: "NEVER MISS A FREE STEAM GAME." A subline names the three facts the product actually delivers: OS keyring credentials, live Steam discovery, assisted claims behind a hard URL guard.

## Key moments (the middle)
- Steam Discovery: Live discovery across Steam Store, IsThereAnyDeal v2 and GamerPower (Steam offers only).
- OS Credential Vault: Credentials go through the OS keyring, never plaintext on disk.
- Bulletproof Safety Guardrails: Assisted claim queue with strict URL validation through `sfv_core::url_guard`.

## Outro / punchline
"Open source. Steam free games, an OS-backed credential vault and an assisted claim flow that never fakes a success." -> geometric vault mark, version v1.0.0 and GitHub link. No store logos, no invented badges.

## User flow worth showing
1. Dashboard opening with live free Steam game cards popping in.
2. Clicking "Claim" and seeing the assisted claim queue verify the offer with no auto-claim.
3. Terminal CLI view running `steamfreevault doctor` and verifying database health.

## Tone
- Preset: cinematic
- Creative direction: elite cyber-vault security briefing meets high-speed game looting
- Interpretation: dramatic pacing, bold typography, high-contrast dark theme, confident restraint.

## Format: landscape — 1920x1080
## Duration: 20s

## Visual identity (from the project)
- Background: #0d1117 (`--bg-canvas`)
- Surface: #151b23 (`--bg-surface`), elevated #1c2430 (`--bg-elevated`)
- Accent: #38bdf8 (`--accent`, sky blue)
- Success: #4ade80 (`--status-success`), warning #fbbf24, danger #f87171
- Text: #e6edf3 primary, #9fb0c3 secondary, #8496ab muted
- Sans font: 'Plus Jakarta Sans', 'Segoe UI', system-ui
- Mono font: 'JetBrains Mono', 'Cascadia Mono'
- Strongest visual element: dark vault card grid with live status badges
- Implemented in `brag-output/composition/style.css` as plain CSS; the project has no Tailwind dependency.

## Share copy (draft)
Never miss a free Steam game again. SteamFreeVault: the open-source Rust and Tauri v2 suite for Steam free-game discovery and assisted claims. Check it out on GitHub!

## Audio direction
- Role: cinematic support with electronic pulse
- Music: energetic tech synth bed
- Music treatment: starts at 0s, full volume presence, clean fade-out at end
- Music cue guidance: cue 1 at hook slam (0.5s), cue 2 at discovery sequence (4.0s), cue 3 at secure vault check (10.0s), cue 4 at outro (17.0s)
- Audio-reactive treatment: subtle pulse on the vault core presence
- SFX posture: moderate, motion-matched mechanical clicks and success chimes
- Audio-coupled moments: card pop-ins, claim button clicks, terminal success tick
- Restraint rule: no obnoxious cartoon sounds; clean high-end tech audio only

## Storyboard

### Scene 1 — Hook — 3.0s
- What's on screen: Dark vault background with glowing grid. Big bold headline slams in: "NEVER MISS A FREE STEAM GAME."
- Sequential/interaction: yes — headline lines appear on beat.
- Audio intent: dramatic tension build with deep bass hit.
- Audio-coupled idea: beat-aligned text slam.
- Music: tech synth intro.
- Transition mood: hard cut → Scene 2.

### Scene 2 — Steam Discovery — 5.0s
- What's on screen: Dashboard showing three live Steam offer sources (Steam Store, IsThereAnyDeal v2, GamerPower) beside the five registered adapter cards that still report Unsupported (Epic, GOG, Amazon, itch.io, IndieGala).
- Sequential/interaction: yes — the three live source cards slide in one by one, then the adapter row fades in with muted styling.
- Audio intent: high-speed discovery rhythm.
- Audio-coupled idea: card slide sound on each arrival.
- Music: driving electronic beat.
- Transition mood: slide → Scene 3.

### Scene 3 — Secure Vault & Guardrails — 6.0s
- What's on screen: OS Native Credential Vault badge and URL Guard validation screen (`sfv_core::url_guard`) protecting against malicious links.
- Sequential/interaction: yes — shield icon locks into place with security checkmark.
- Audio intent: reassuring high-tech lock sound.
- Audio-coupled idea: secure chime on lock.
- Music: ambient tech swell.
- Transition mood: crossfade → Scene 4.

### Scene 4 — Outro — 6.0s
- What's on screen: SteamFreeVault logo, version v1.0.0, GitHub repository badge (`mertgoevse-wq/SteamFreeVault`), and final call to action.
- Do not show a CLI mockup in this scene: the outro names only verifiable facts.
- Sequential/interaction: none.
- Audio intent: triumphant closing chord.
- Audio-coupled idea: final chime.
- Music: fade out.
- Transition mood: clean end.

**Music mood for this video:** cinematic
**Audio summary:** driving tech electronic bed with crisp mechanical SFX and high-tech chimes.
