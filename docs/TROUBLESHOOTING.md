# Troubleshooting

This guide covers common runtime, authentication, storage, and storefront issues in Project Aurora (`SteamFreeVault`). Start every investigation by running:

```bash
steamfreevault doctor --json
```

Review the JSON output for database integrity, lock state, keyring backend, and provider health before changing configuration.

## OS keyring and credential vault issues

Project Aurora stores optional API keys (`steam_web_api_key`, `itad_api_key`) and account tokens through `crates/sfv-auth/src/vault.rs` under service name `SteamFreeVault`.

### Linux: `HEADLESS_ENV_NO_PLAINTEXT_DISK` instead of `LINUX_SECRET_SERVICE`

On Linux, persistent secret storage requires a running Freedesktop Secret Service daemon (`gnome-keyring` or `kwallet` with Secret Service enabled) and `libsecret-1-0`.

- If you are on a desktop session, verify `libsecret-1-0` is installed and your login keyring is unlocked.
- If you are running on a headless server, container, or SSH session, Aurora intentionally falls back to `HeadlessEnvVault` (`HEADLESS_ENV_NO_PLAINTEXT_DISK`) and never writes plaintext secrets to disk. Supply credentials through process environment variables instead:
  - `SFV_STEAM_API_KEY`
  - `SFV_ITAD_API_KEY`
  - `AURORA_TOKEN_<STORE_ID>_<ACCOUNT_ID>`

### Windows: Credential Manager access errors

- Confirm you are running as a standard interactive user session rather than a restricted service account without a user credential store.
- Open Windows Credential Manager (`Windows Credentials` > `Generic Credentials`) and check for stale `SteamFreeVault` entries if a saved key fails to update.

### macOS: Keychain prompt or permission denied

- Allow `steamfreevault` or `Project Aurora` to access the `SteamFreeVault` item in Keychain Access when prompted.
- If you rebuilt the binary locally, macOS may treat the new unsigned binary as a separate application and ask for Keychain authorization again.

## Windows WebView2 issues

The Tauri v2 desktop application renders its UI using Microsoft Edge WebView2 on Windows.

- Blank window or immediate startup failure on Windows 10: install or repair the Microsoft Edge WebView2 Evergreen Runtime from Microsoft.
- Rendering glitches on older GPU drivers: update your display driver and test launching with WebView2 hardware acceleration disabled via environment variable `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--disable-gpu"` to isolate driver bugs.
- Verify the binary can still access local storage by running `steamfreevault doctor --json` from PowerShell.

## Provider rate limits (`429 Too Many Requests`)

Storefront and aggregator APIs enforce rate limits. When an upstream endpoint returns HTTP `429`, `crates/sfv-providers/src/http.rs` reads the `Retry-After` header (defaulting to 60 seconds) and records `ProviderHealthStatus::RateLimited` without hammering the server.

- Wait for the cooldown window to pass before triggering another manual scan.
- Avoid setting aggressive daemon intervals. Valid scan intervals are `15`, `30`, `60`, `120`, `240`, `360`, `720`, or `1440` minutes (default is `120` minutes per provider). You can adjust the CLI daemon interval with:

```bash
steamfreevault daemon --interval-minutes 120
```

- Check per-provider health and next scheduled sync time with `steamfreevault providers list` or `steamfreevault providers check`.

## Steam OpenID sign-in and library sync issues

Steam authentication uses official OpenID 2.0 with a temporary loopback listener on `127.0.0.1` and a 128-bit `sfv_nonce` (`crates/sfv-auth/src/openid.rs`).

- Browser does not return to Aurora: check whether a local firewall or browser privacy extension blocked the redirect to `http://127.0.0.1:<port>/callback`.
- Nonce expired or mismatch: restart the sign-in flow from Settings; do not reuse old callback URLs from browser history.
- Steam sign-in succeeds, but owned library count is empty or unavailable:
  1. Confirm you configured a personal Steam Web API key in Settings (or `SFV_STEAM_API_KEY` in headless mode).
  2. Confirm your Steam profile's Game Details privacy setting is visible to the API key owner so `GetOwnedGames` returns your library.
  3. Re-run library sync and check `steamfreevault status --json`.

## Missing or unknown price status

Project Aurora uses `PriceStatus` (`crates/sfv-core/src/price.rs`) with four explicit states: `Known`, `Unknown`, `Invalid`, and `NotApplicable`.

- Why is an offer not marked Free to Keep? `PriceStatus::is_verified_free()` returns `true` only when the price is `Known`, `amount_minor == 0`, currency is explicit, and `verified == true`. A missing, null, or malformed upstream price becomes `Unknown` or `Invalid` and is never treated as zero.
- Why is verifiable savings blank or omitted? `verifiable_savings_minor` computes savings only when both original and current prices are `Known`, share the exact same ISO currency code, the current price is verified, and `original > current`.
- Regional storefront feeds occasionally omit price blocks for region-locked items. Check your configured region code (`cc`) in Settings or via `steamfreevault config show`.

## Database lock or migration recovery

- Concurrent scan error: `<data_dir>/scan.lock` prevents overlapping scans between the desktop app and CLI daemon. If no scan is running and a stale process crashed, verify no `steamfreevault` process is active and retry.
- Pre-migration recovery snapshot: before applying schema migrations, `apply_migrations` writes a verified backup to `<data_dir>/steamfreevault.db.pre-migration-<timestamp>-<pid>.bak`.
- Restoring a backup:

```bash
steamfreevault backup
steamfreevault restore /path/to/backup.db
```

`restore` validates SQLite integrity before replacing the live database file.
