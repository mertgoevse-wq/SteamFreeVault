# Übergabe an Claude Code

Stand: 2026-12-17. Dieses Dokument beschreibt die Recovery-Phase vom 2026-12-16 und ist seither überholt. Der Arbeitsbaum wurde inzwischen auf `main` konsolidiert, der Feedparser ist repariert, und die Quality-Gates laufen grün. Vor jeder weiteren Arbeit die Abschnitte "Aktueller Gitstand" und "Self-verified gate results" in `docs/AUTONOMOUS_TASKS.md` lesen; die historischen Befunde unten gelten für den damaligen Commit, nicht für heutige Commits.

## Aktueller Stand (2026-12-17)

- Branch: `main`, ein einziger Worktree unter `C:\Users\Win11 Pro\Desktop\SteamFreeVault`.
- Alle Feature-Branches wurden squash-/rebase-frei sequenziell in `main` gemerged (Commit `c8e76be`).
- Feedparser (`crates/sfv-providers/src/feeds.rs`) kompiliert mit quick-xml 0.41, alle drei Regressionstests sind grün.
- Gemessene Gates auf `c8e76be` plus Dokumentkorrekturen: `cargo fmt --all -- --check` Exit 0, `cargo clippy --workspace --all-targets -- -D warnings` Exit 0, `cargo test --workspace` 99 Tests / 0 Fehler, `pnpm --dir apps/desktop lint|typecheck|test` Exit 0 / 16 Vitest-Tests.
- Security: `cargo deny check advisories licenses bans sources` Exit 0, `pnpm --dir apps/desktop audit --audit-level=moderate` "No known vulnerabilities found", Tauri-Lockfile synchron (`cargo check --locked`), CI-Run `49932998673` grün.
- Die Abschnitte "Offener Buildblocker: Feedparser" bis "Vorbereitete CI- und Dependencyänderungen" sind historisch und beschreiben den Stand vor der Konsolidierung.

## Sofortiger Einstieg

1. `CLAUDE.md`, die globalen Benutzerregeln und dieses Dokument lesen.
2. `git status --short --branch`, `git rev-parse HEAD` und die vorhandenen Diffs prüfen. Alle lokalen Änderungen erhalten. Nicht zurücksetzen, nicht pauschal stagen und keinen neuen Worktree ohne Zustimmung erstellen.
3. Den Feedparser in `crates/sfv-providers/src/feeds.rs` für quick-xml 0.41 reparieren. Drei Regressionstests sind bereits geschrieben. Das Verhaltens-RED ist dokumentiert; der Produktionsfix fehlt noch.
4. Provider- und CI-Diffs reviewen, Storage-Prüfungen wiederholen und anschließend die gemeinsamen Rust- und Tauri-Gates ausführen.
5. Erst nach überprüften Ergebnissen Dokumentation aktualisieren, kleine Conventional Commits erstellen und pushen. Die ursprüngliche Freigabe für Commit und Push gilt für die Fortsetzung; sie ist kein Grund, den derzeit blockierten Stand als fertigen Meilenstein auszugeben.

Der vorige Chat hat zum Abschluss nur den Gitstand geprüft und diese Übergabe geschrieben. Er hat den Parser nicht repariert und keine weiteren Produktänderungen vorgenommen.

## Arbeitsverzeichnis und Gitstand

- Arbeitsverzeichnis: `C:\Users\Win11 Pro\Desktop\SteamFreeVault`
- Repository: https://github.com/mertgoevse-wq/SteamFreeVault
- Dieser Abschnitt ist historisch: Er beschreibt den Stand vor der Branch-Konsolidierung. Aktueller Branch ist `main`; der aktuelle HEAD ist über `git rev-parse HEAD` zu ermitteln. Ausgangscommit der Aurora-Arbeit war `c8e76bed55883e113c97c83e61bde603852b0bca`.
- Windows 11 Pro, PowerShell als primäre Shell, Bash zusätzlich verfügbar.
- In dieser Recoveryphase wurde noch nichts committet oder gepusht. Es wurde kein Worktree erstellt.
- Die zuletzt abgefragten Agenten waren nicht mehr erreichbar. Nicht auf Ergebnisse vermeintlich weiterlaufender Agenten warten.

Unmittelbar vor dem Schreiben dieser Übergabe frisch geprüft: 21 getrackte Dateien geändert, 786 hinzugefügte und 646 entfernte Zeilen, dazu eine ungetrackte SQL-Datei. Diese Zahlen schließen die Änderung an `docs/HANDOFF.md` selbst nicht ein. `git diff --check` endete mit Exit 0. Git meldete LF-zu-CRLF-Warnungen, keine Whitespacefehler.

Die offenen Entwicklungsänderungen:

```text
 M .github/workflows/ci.yml
 M Cargo.lock
 M Cargo.toml
 M apps/desktop/package.json
 M apps/desktop/pnpm-lock.yaml
 M apps/desktop/src-tauri/Cargo.lock
 M apps/desktop/src-tauri/Cargo.toml
 M crates/sfv-providers/src/amazon.rs
 M crates/sfv-providers/src/capabilities.rs
 M crates/sfv-providers/src/epic.rs
 M crates/sfv-providers/src/error.rs
 M crates/sfv-providers/src/gog.rs
 M crates/sfv-providers/src/indiegala.rs
 M crates/sfv-providers/src/itch.rs
 M crates/sfv-providers/tests/multistore_adapters_test.rs
 M crates/sfv-providers/tests/provider_tests.rs
 M crates/sfv-providers/tests/registry_test.rs
 M crates/sfv-storage/src/backup.rs
 M crates/sfv-storage/src/migrations.rs
 M crates/sfv-storage/tests/migration_test.rs
 M crates/sfv-storage/tests/storage_tests.rs
?? crates/sfv-storage/migrations/20261216000002_remove_synthetic_account.sql
```

## Ziel der Fortsetzung

SteamFreeVault soll als Universal Gaming Vault weiterentwickelt werden. Vor neuen Features müssen produktive Aufrufpfade, Sicherheit, Datenmigrationen und CI stimmen. Frühere Fertigstellungsbehauptungen sind nicht ungeprüft zu übernehmen.

Der User möchte autonome Arbeit mit passenden Skills und Agenten, Unslop-Prüfungen, gepflegten READMEs und Übersetzungen sowie regelmäßigen verifizierten Commits und Pushes. Ablauf: Inspect → Prioritize → Implement → Test → Review → Fix → Retest → Document → Commit → Push.

Langfristig gehören Multistore-Discovery, getrennte Accounts und Bibliotheken, sichere Claim-Zustände mit Reconciliation, DLC-Abhängigkeiten, Metadaten, Medien, Details, Scheduler, Kalender, UX, CLI, Security, native Tests und Packaging dazu. Das ist ein Ziel, kein aktueller Implementierungsnachweis.

## Offener Buildblocker: Feedparser

Die Dependency-Sanierung aktualisierte quick-xml im Rootmanifest von 0.37 auf 0.41. In `crates/sfv-providers/src/feeds.rs` verwendet der Parser noch `BytesText::unescape()`. Diese Methode wurde entfernt. Der CI-Agent meldete deshalb `E0599` bei `cargo check --locked -p sfv-providers -p sfv-storage`, damals an `feeds.rs:78`.

Drei Regressionstests wurden bereits in `crates/sfv-providers/tests/provider_tests.rs` ergänzt:

- `rss_decodes_entities_without_losing_surrounding_text`: Textentities korrekt auflösen und umgebende Leerzeichen erhalten.
- `rss_preserves_cdata_as_literal_text`: CDATA als literalen Text übernehmen, darin `&amp;` nicht erneut decodieren.
- `atom_decodes_link_attribute_entities`: `&amp;` in Atom-href zu `&` decodieren.

Der alte Parser ignoriert CDATA, behandelt GeneralRef nicht und übernimmt Atomattribute roh mit `String::from_utf8_lossy`. `e.attributes().flatten()` verschluckt Attributfehler. `trim_text(true)` kann bei der neuen Eventaufteilung Leerzeichen an Entitygrenzen verlieren.

### Bereits belegtes Verhaltens-RED

Eine separate temporäre Quellkopie wurde ausschließlich für den Nachweis der bisherigen Parserfehler erstellt. Nur dort wurde quick-xml auf `=0.37.5` festgesetzt. Gemeinsame Quellen, Manifeste und Lockfiles wurden nicht zurückgesetzt. Die Kopie ist kein Worktree und nutzte den gemeinsamen `target`-Ordner als Buildcache.

Pfad: `C:\Users\WIN11P~1\AppData\Local\Temp\sfv-feed-baseline-1b4ge510`

Ausgeführter PowerShell-Befehl:

```powershell
$env:CARGO_TARGET_DIR = "$PWD\target"; cargo test --offline --manifest-path "C:\Users\WIN11P~1\AppData\Local\Temp\sfv-feed-baseline-1b4ge510\Cargo.toml" -p sfv-providers --test provider_tests
```

Ergebnis: Compile erfolgreich, 9 Tests, 7 bestanden, 2 erwartete Assertionfehler, Exit 101.

```text
atom_decodes_link_attribute_entities
  links:  https://store.steampowered.com/app/772200/?a=1&amp;b=2
  rechts: https://store.steampowered.com/app/772200/?a=1&b=2

rss_preserves_cdata_as_literal_text
  links:  ""
  rechts: "Rock &amp; Roll"
```

Der Entitytexttest war mit der alten Version bereits grün. Er schützt bestehendes Verhalten beim APIwechsel. Dieses RED muss nicht nochmals durch eine alte Dependency im produktiven Arbeitsbaum hergestellt werden. Die temporäre Dependency ist keine Lösung für die Sicherheitswarnungen.

### Bereits recherchierte APIs

Im Registryquellcode von quick-xml 0.41 bestätigt:

- `BytesText::xml10_content()` decodiert Text und normalisiert XML-1.0-Zeilenenden.
- `Event::GeneralRef` liefert Referenzen getrennt von `Text`.
- `BytesRef::resolve_char_ref()` löst numerische Referenzen.
- `quick_xml::escape::resolve_predefined_entity()` löst die vordefinierten benannten Entities.
- `Attribute::decoded_and_normalized_value(version: XmlVersion, decoder: Decoder)` ist die aktuelle Attribut-API.
- `decode_and_unescape_value()` ist deprecated und keine geeignete Lösung für Clippy mit `-D warnings`.

Vor Implementierung die konkreten Typen und die Versionsbehandlung im lokalen Registryquellcode prüfen. Die bisher gefundene Methode `xml_version()` liegt in `events/mod.rs`; ein entsprechender Readerzugriff wurde nicht nachgewiesen. Registryquellen nicht verändern.

Nächster technischer Schritt: minimale Parseranpassung, gezielte Tests, Formatierung, Clippy und Gesamtsuite. Keine fachfremde Refaktorierung und keine Abschwächung der Assertions.

## Vorbereitete Provideränderungen

Ein früherer Agent bearbeitete ausschließlich die fünf Storeadapter, Capabilities, Fehler und zugehörige Tests.

- Epic, GOG, Amazon, itch und IndieGala liefern für nicht implementierte Discovery-, Library- und Claim-Funktionen typisierte `ProviderError::Unsupported { store_id, capability }` statt erfundener Angebote, Bibliotheksdaten oder Claim-Erfolge.
- Für diese fünf Stores sind alle sieben Capabilities `Unsupported`: Discovery, LibraryImport, Authentication, AutoClaim, AssistedClaim, DrmFreeDownload und KeyRedemption.
- DryRun wird mangels echter Simulation der Capability AutoClaim zugeordnet, Assisted der Capability AssistedClaim.
- Konstruktoren, Namen, StoreIDs und Traitsignaturen bleiben erhalten. Steam AutoClaim bleibt deaktiviert.
- Der Registryfallback lautet `Unsupported` mit der Begründung `Not implemented or unsupported`.

Der Agent meldete vor der Implementierung 30 fehlgeschlagene Adapterregressionen sowie 4 fehlgeschlagene und 2 erfolgreiche Registrytests. Danach waren scoped rustfmt und Diffprüfung grün. Ein Cargo-GREEN nach dieser Implementierung fehlt. Der vollständige Produktionsdiff muss noch reviewt werden.

Das Entfernen der Fakes ist keine echte Integration dieser Stores.

## Vorbereitete Storageänderungen

Ein anderer Agent bearbeitete ausschließlich `crates/sfv-storage`. Der Hauptagent hat die Diffs gelesen, die Gates aber noch nicht selbst frisch wiederholt.

- `apply_migrations` registriert die Versionen 1, `20261216000001` und `20261216000002`.
- Bestehende historische SQL-Migrationen wurden nicht verändert.
- Integrität und Fremdschlüssel werden geprüft. Pending-Migrationen und Ledgerwrites laufen in einer gemeinsamen Transaktion.
- Vor Änderungen an einer bestehenden dateibasierten DB wird ein SQLite-Onlinebackup aus dem Lesesnapshot erstellt. WAL-Daten sind damit einbezogen.
- Der Backupname nutzt UTC-Nanosekunden und PID; `create_new(true)` verhindert Überschreiben.
- Bei fehlenden Pending-Migrationen wird kein Backup erzeugt. Fehler sollen die Migration zurückrollen.
- Die neue, noch ungetrackte Migration entfernt `steam-legacy-account` nur dann, wenn der synthetische Steamaccount weder durch Entitlements noch Capabilities referenziert wird. Referenzierte Daten bleiben erhalten.
- Acht Migrationstests verwenden den echten produktiven Runner. Themen: frisches Schema, v1-Datenerhalt ohne erfundene Ownership, Idempotenz, Rollback, WAL-Backup, Capabilityreferenzen, Recoverybackup und vorhandene FK-Verletzungen.

Vom Agenten als erfolgreich gemeldet:

```text
cargo fmt -p sfv-storage -- --check
cargo clippy -p sfv-storage --all-targets --no-deps -- -D warnings
cargo test -p sfv-storage
```

Gemeldetes Ergebnis: 8 Migrationstests und 4 bestehende Storagetests bestanden. Das ist ein Agentenbericht, kein nachträglich selbst wiederholter Gesamtgate.

Bekannte Grenzen: historische Claims und Cachezeilen besitzen keine belastbare Accountprovenienz. Der Produktbackfill deckt vorhandene Offers mit Steam-AppID ab, nicht alle Packages, Bundles, nachträglich eingefügten Offers oder Crossstore-Mappings. Repository-APIs und produktive Universalintegration fehlen. Account-/Storekonsistenz, Capability-FK, nullable Composite Keys, globale EntitlementIDs und Metadatenkonflikte benötigen weitere Prüfung. Der Runner verwendet `MAX(version)` ohne Checksummen-, Lücken- oder Zukunftsversionsprüfung. Konkurrenz, Backuprechte, Aufbewahrung, Restore und gezielte Backup-I/O-Fehlertests bleiben offen.

## Vorbereitete CI- und Dependencyänderungen

Ein dritter Agent bearbeitete CI, Manifeste und Lockfiles.

- CI-Trigger für main/dev, Root- und Tauri-Prüfungen auf Windows/Linux, Frontendbuild vor Tauri, Audit beider Lockfiles und `--locked` ergänzt beziehungsweise angepasst.
- MSRV auf Rust 1.89, quick-xml auf 0.41, rusqlite auf 0.41 und libsqlite3-sys auf 0.39.1 aktualisiert.
- Tauri enthält zusätzlich transitive quick-xml 0.42.0.
- Node 24 und direkte Desktopdependency `@types/node` 24.19.5. Zuvor maskierten übergeordnete `node_modules` den fehlenden Typeneintrag lokal; CI kannte `process.env` in `playwright.config.ts` nicht.
- Keine Advisoryausnahmen hinzugefügt.

Hintergrund laut Untersuchung: RUSTSEC-2026-0459 betraf libsqlite3-sys 0.30.1; RUSTSEC-2026-0194 und RUSTSEC-2026-0195 betrafen quick-xml 0.37.5. Ein aktueller Auditlauf fehlt. Die neuen Versionen allein sind kein bestandenes Securitygate.

Der Agent meldete frozen pnpm install, Lint, Typecheck, 16 Vitest-Tests, Produktionsbuild, 8 Chromium-Playwright-Tests, YAML-/CI-Strukturprüfungen, Root-/Tauri-Formatierung und Diffprüfung als erfolgreich. Root-/Tauri-Clippy und Gesamttests sind durch den Feedparser blockiert. Der vollständige CI-/Lockfilediff muss noch reviewt werden.

`cargo-audit` war lokal nicht installiert. Der untersuchte Remote-Mainrun `49857319635` war fehlgeschlagen. Es gab keinen Push und keinen neuen verifizierten Remote-CI-Lauf in dieser Recoveryphase.

## Aussagekraft der bisherigen Prüfungen

| Prüfung | Ergebnis | Herkunft und Grenze |
| --- | --- | --- |
| Gitstatus, HEAD, Diffstat, `git diff --check` | Exit 0 | Zum Übergabeabschluss frisch selbst ausgeführt, vor Änderung dieser Datei |
| `cargo test --workspace` vor der Recovery | 54 Tests bestanden, 6 Providerwarnungen | Früher selbst ausgeführt; alte Tests bestätigten teilweise Fakes, kein Gate für den aktuellen Diff |
| Frontend-Lint, Typecheck, Vitest vor der Recovery | 16 Tests bestanden | Früher selbst ausgeführt; vor aktuellen Dependencyänderungen |
| Feedregressionen mit alter XML-Version in Tempkopie | 7 bestanden, 2 erwartete Fehler | Selbst ausgeführt, Output gelesen; absichtliches RED |
| Storage-Gates nach Änderungen | 8 Migrationstests und 4 Storagetests bestanden | Agentenbericht, Diffs gelesen, frische eigene Wiederholung offen |
| Frontend nach CI-/Typenfix | 16 Vitest- und 8 Playwright-Tests bestanden | Agentenbericht, kein Nachweis einer nativen Tauri-Sitzung |
| Aktueller Root-/Tauri-Gesamtgate | Nicht bestanden beziehungsweise nicht abgeschlossen | Feedparser kompiliert nicht mit quick-xml 0.41 |
| Aktuelle Securityaudits, Linuxpakete, Installer, Release | Nicht verifiziert | Nicht als fertig oder releasefähig darstellen |
| Reale Account-/Lizenzerwerbstests | Nicht durchgeführt | Benötigen Autorisierung und gegebenenfalls Benutzeraktion |

## Weitere Befunde für die nächste P0-Runde

Diese Befunde stammen aus früherer Codelektüre. Vor Änderungen aktuelle Aufrufpfade prüfen und Regressionstests schreiben.

- `crates/sfv-claims/src/engine.rs`: `descriptor_only` verwendet einen No-op-Opener, während ein Ergebnis eine erfolgte Browseröffnung behaupten kann.
- Derselbe Claimpfad führt Livepreisprüfung nur bei vorhandenem Steamverifier und Steam-AppID aus. Ein fehlender Verifier darf keine sichere Erwerbsfreigabe vortäuschen.
- `ClaimQueueManager::step_next` propagiert Providerfehler vor Queue-/Historyupdates. Unverändertes Pending könnte blinde Wiederholungen begünstigen. Reconciliation und Validierung von `offer_id` sowie `is_simulated` prüfen.
- `verify_assisted_claim`: konkrete Accountbindung und erneute URLvalidierung prüfen. Nur bestätigter Besitz für das konkrete Konto darf als extern verifiziert gelten.
- `crates/sfv-claims/src/safety.rs`: zukünftige `starts_at` und tatsächliche Regionsbedingungen sind nicht ausreichend berücksichtigt.
- `crates/sfv-core/src/universal_offer.rs`: Preise als `u64` statt unbekanntem Preiszustand, Strings für Region/Zeit und vereinfachte Claimfähigkeit. Unbekannt ist nicht null. Defaults dürfen keine plausiblen Fakeangebote erzeugen.
- `apps/desktop/src-tauri/src/state.rs`: Produktivregistry enthält nur GamerPower, Steam, ITAD und AuthorizedFeed, keine Integration der Universaladapter. `get_secret(...).unwrap_or(None)` verschluckt Vaultfehler.
- GamerPower besitzt noch Steam-only-Fetch/-Filter. Multistore-Discovery ist damit nicht erledigt.
- Bestehende Statusdokumentation übertreibt den Nachweis für M16 bis M20. Produktive Aufrufpfade und Evidenzmatrix fehlen.

## Priorisierte Wiederaufnahme

1. Feedparser reparieren und die drei vorhandenen Regressionen grün bekommen.
2. Provider-, Storage- und CI-Diffs prüfen, offene Fehler mit TDD beheben und aktuelle Gates ausführen.
3. Claim-/Core-Sicherheit mit Tests sanieren: fehlende Verifikation, falsche Öffnungsbehauptungen, Fehlerzustände und Reconciliation, Accountbindung, Preis, Zeit, Region und DLC-Basisbesitz.
4. Realitätstracking aktualisieren. Inzwischen angelegt: `docs/FEATURE_EVIDENCE_MATRIX.md`, `docs/AUTONOMOUS_TASKS.md`, `docs/AURORA_ROADMAP.md`, `docs/PRODUCT_VISION.md` und `docs/BLOCKERS.md`. Die Tracking-Dokumente `PROJECT_STATUS.md`, `ROADMAP.md`, `OPEN_TASKS.md`, `CHANGELOG.md` wurden am 2026-12-17 auf den belegten Stand gebracht.
5. Vor einem Meilensteincommit `PROJECT_STATUS.md`, `ROADMAP.md`, `OPEN_TASKS.md`, `CHANGELOG.md` und `docs/UNSLOP_AUDIT.md` auf den belegten Stand bringen. Unverifizierte Stores eindeutig als Unsupported/Blocked kennzeichnen.
6. Verifizierte Änderungen in kleinen Conventional Commits pushen. Kein Force-Push. PR gegen main erst mit ehrlichem Prüfstatus. Keine Branch-Schutzumgehung und kein unsicheres Stable-Release.
7. Danach echte Multistorefunktionen, Accountintegration und übrige Produktziele schrittweise implementieren. Keine neuen Fakes als Ersatz für nicht verfügbare Schnittstellen.

Zusätzlich zu lesen: `OPEN_TASKS.md`, `ROADMAP.md`, `CHANGELOG.md`, `SECURITY.md`, `PRIVACY.md`, `docs/DECISIONS.md`, `docs/THREAT_MODEL.md`, `docs/RESEARCH.md`, `docs/UNSLOP_AUDIT.md`, `docs/PHASE2_BASELINE_AUDIT.md`, `docs/SECURITY_REVIEW_PHASE2.md`, `docs/UNIVERSAL_VAULT_PLAN.md`, `crates/sfv-providers/src/traits.rs` und `crates/sfv-core/tests/universal_offer_test.rs`. Existenz und Aktualität im neuen Chat prüfen.

## Prüfkommandos

Die Root- und Tauri-Lockfiles sind getrennt. `apps/desktop/src-tauri` ist aus dem Root-Workspace ausgeschlossen.

```powershell
cargo fmt --all -- --check
cargo test --locked -p sfv-providers --test provider_tests
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo check --locked --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo clippy --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop build
pnpm --dir apps/desktop test:e2e
```

Zusätzlich Securityaudits für beide Rust-Lockfiles, `cargo deny check`, `pnpm audit` und Secretscan durchführen. Verfügbarkeit der Tools und Projektkonfiguration vorher prüfen. Ein fehlendes Tool ist kein erfolgreicher Gate. Tatsächliche Remote-CI prüfen.

Unslop-Gates benötigen Toolchain, deterministische Scanner und gerenderte Prüfung. Für UI-Meilensteine Screenshots bei 1280×720, 1366×768, 1920×1080 und 2560×1440, jeweils hell/dunkel. Browser-E2E ersetzt keinen Test der echten Tauri-App. Windows- und Linuxpakete, Signaturen, SHA256SUMS, SBOM, Installationen und Benchmarks nur bei tatsächlichem Nachweis als geprüft bezeichnen.

## Sicherheits- und Arbeitsgrenzen

- Gemeinsame Fachlogik bleibt in `sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims` und `sfv-scheduler`. Nicht in CLI- oder Tauri-Handlern duplizieren.
- Tests zuerst, tatsächliches RED beobachten, minimale Implementierung, GREEN und Gesamtsuite. Formatierung und Lint nach Änderungen. Keine Regeln deaktivieren, um grüne CI vorzutäuschen.
- Steam AutoClaim bleibt `AUTO_CLAIM_UNSUPPORTED`, solange keine passende offizielle autorisierte Valve-Schnittstelle existiert. Keine entsprechende API behaupten.
- Alle externen Links durch `sfv_core::url_guard::validate_external_url`. Keine `steam://install/`- oder `steam://run/`-Links, keine ungeprüften Redirectziele und keine pauschale HTTPS-Freigabe für sicherheitskritische Vorgänge.
- Nur exakt null Endpreis. Unbekannter Preis blockiert. Keine kostenpflichtigen Bestellungen, Abonnements, Mitgliedschaften oder DLC-Hauptspielkäufe. Keine Spielpakete herunterladen oder installieren.
- Kein Umgehen von CAPTCHA, 2FA, Bot-Schutz, Rate Limits oder Regionen. Keine nicht autorisierten Checkout-Schnittstellen. Keine automatischen Gewinnspiele, Newsletter, Referrals, Bewertungen oder Social-Media-Aufgaben.
- Browseröffnung ist kein Erwerb, DryRun keine echte Lizenz, erhaltener Key keine eingelöste Lizenz. Simulierte Erfolge erzeugen keine echten Bibliothekseinträge. Nach Netzwerkfehlern vor einem Retry zuerst Besitz beziehungsweise Erwerbszustand abgleichen.
- Account-, Store- und Produktidentitäten getrennt halten. Keine allein titelbasierte Produktverschmelzung oder erfundene Metadaten. Besitznachweise müssen zum konkreten Konto gehören.
- Keine Klartextpasswörter, fremden Browser-Cookies oder geteilten Store-Credentials. Discovery und Metadaten erhalten keine Store-Credentials. Keine Secrets in Logs, Backups oder GitHub.
- Den privaten Updaterschlüssel unter `C:\Users\Win11 Pro\.steamfreevault\tauri-updater.key` niemals lesen, loggen oder committen. Historische Aussagen über GitHub-Secrets oder Zertifikate sind hier nicht frisch verifiziert.
- Keine historischen produktiv angewendeten Migrationen ändern. Migrationsverhalten ausschließlich über den echten produktiven Runner testen.
- Reale Accountanmeldungen, 2FA und Erwerbstests benötigen erforderliche Benutzeraktion beziehungsweise ausdrückliche Autorisierung. Keine fremden Client Secrets und keine ungeprüften Skripte oder GPL-Komponenten übernehmen.
- Remote-Webseiten und Video-Embeds von privilegiertem Tauri-IPC isolieren. Keine unerlaubten YouTube-Downloads oder Weiterverteilung geschützter Medien.
- Alle vorhandenen Benutzeränderungen erhalten. Kein destruktives Zurücksetzen, ungefragtes Überschreiben lokaler Daten, pauschales `git add .` oder Force-Push. Keine Secretsdateien committen.
- Keine kostenpflichtige Bild-, Video- oder Cloudgenerierung ohne erforderliche Freigabe. Bei nativer Desktopsteuerung Windows-MCP-Screenshot zuerst und danach `ControlStatus` mit `release=true`.
- Deutsch mit korrekten Umlauten. Dokumentation sachlich, gerade Anführungszeichen, keine Gedankenstriche als Satzzeichen. Relevante Projekt-Skills anwenden, aber bereits abgeschlossene einmalige Setups nicht blind wiederholen.
- Commitabschluss: `Co-Authored-By: Claude Code <noreply@anthropic.com>`. PR-Beschreibungen enden gemäß Harnessvorgabe mit `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.

## Lokale Nachweise und Verbindungsstatus

Frühere Taskausgaben liegen unter:

```text
C:\Users\Win11 Pro\AppData\Local\Temp\claude\e7a6e6fa55f1b0dc\836f694b-7809-44af-a816-328e31bf585a\tasks\
```

- `b99cs1e97.output`: Feed-Verhaltens-RED in temporärer Baselinekopie.
- `bkmst44hg.output`: alter Workspace-Testlauf vor Recoveryänderungen.
- `bm96ha0p1.output`: alter Frontend-Lint-/Typ-/Vitestlauf.
- `accc9884b22e08d19.output`: früherer Provideragent, falls noch vorhanden.

Das vollständige frühere Transkript liegt lokal unter:

```text
C:\Users\Win11 Pro\.claude\projects\C--Users-Win11-Pro-Desktop-SteamFreeVault\836f694b-7809-44af-a816-328e31bf585a.jsonl
```

Diese Dateien können temporär sein. Nur bei benötigten Details lesen; keine Secrets aus anderen Dateien einsammeln.

Zuletzt gemeldete MCP-Verbindungsfehler betrafen decepticon, soundforge, plugin:agent-discovery:github und plugin:github:github. Letzteres meldete einen fehlerhaft formatierten Authorizationheader. Das sind Verbindungsfehler, kein Nachweis fehlender Konfiguration oder Berechtigung. `gh` funktionierte zuvor zur CI-Inspektion. Keine Credentials oder MCP-Konfiguration eigenmächtig ändern. Die lokale Fortsetzung hängt nicht von diesen Servern ab.

## Starttext für den neuen Chat

Dieser historische Starttext ist überholt. Für die Fortsetzung gilt `docs/AURORA_ROADMAP.md` und `docs/AUTONOMOUS_TASKS.md`: Arbeit ausschließlich auf `main` in einem Worktree, nächste offene Wave aus `AUTONOMOUS_TASKS.md`, Quality-Gates vor jedem Commit.

Stand: Wave M und Wave O sind abgeschlossen; das BRAG-Video wurde gerendert und per ffprobe gemessen. Die Dateien liegen unter `brag-output/composition/out/` und sind per `.gitignore` vom Commit ausgeschlossen. Nächster Schritt ist Wave A auf Implementierungsebene: GamerPower-Plattformumfang und konfigurierbarer `AuthorizedFeedProvider`.
