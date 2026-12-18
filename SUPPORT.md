# Support

Project Aurora (`SteamFreeVault`) is a volunteer-maintained open-source project. There is no paid support desk, commercial SLA, or hosted cloud service.

## Where to get help

- Troubleshooting and common answers: check [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) and [docs/FAQ.md](docs/FAQ.md) first.
- Bug reports: open a structured issue using the Bug report template in [GitHub Issues](https://github.com/mertgoevse-wq/SteamFreeVault/issues/new/choose).
- Feature requests and adapter proposals: open an issue using the Feature request template in [GitHub Issues](https://github.com/mertgoevse-wq/SteamFreeVault/issues/new/choose).
- Security vulnerabilities: do not open a public issue. Report privately through [GitHub Security Advisories](https://github.com/mertgoevse-wq/SteamFreeVault/security/advisories/new) as described in [SECURITY.md](SECURITY.md).

## Collecting diagnostics

Before filing a bug report, run the local diagnostics command and include the sanitized output in your issue.

The shipped CLI binary name is `steamfreevault` (aliased as `aurora` if you create a local shell alias):

```bash
steamfreevault doctor --json
steamfreevault version --json
```

If you are running from a source checkout:

```bash
cargo run --bin steamfreevault -- doctor --json
```

You can also inspect resolved data, config, log, and backup paths with:

```bash
steamfreevault config path
```

## Redacting logs before sharing

Log files under `<data_dir>/logs/steamfreevault.log.*` are automatically scrubbed by `redact_secrets` (`crates/sfv-core/src/logging.rs`) before hitting disk, replacing values associated with `api_key`, `itad-api-key`, `sessionid`, `steamloginsecure`, `authorization`, `token`, `password`, `secret`, and `openid.sig` with `[REDACTED]`.

Even with automatic redaction, review every snippet before pasting it into a public GitHub issue:

- Never paste your Steam Web API key (`SFV_STEAM_API_KEY`), IsThereAnyDeal API key (`SFV_ITAD_API_KEY`), or any `AURORA_TOKEN_*` environment variable.
- Never paste browser cookies, Steam Guard codes, or personal file paths you prefer to keep private.
- Never attach raw `steamfreevault.db` files to public issues if they contain account names, personal notes, or journal entries.

## What is out of scope

- Storefront outages, regional store pricing rules, or account-specific restrictions on Steam, Epic Games Store, GOG, Amazon Prime Gaming, itch.io, or IndieGala.
- Requests to add unauthorized auto-claiming, headless browser scraping, CAPTCHA bypassing, or cookie extraction.
