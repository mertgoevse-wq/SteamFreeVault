export type Locale = 'en' | 'de';

export interface StoreCapabilityCopy {
  store: string;
  capability: string;
  posture: string;
  detail: string;
}

export interface OfferExampleCopy {
  title: string;
  store: string;
  priceStatus: string;
  evidence: string;
  tone: 'verified' | 'warning' | 'danger';
}

export interface DuplicateItemCopy {
  title: string;
  stores: string;
  editionNote: string;
  action: string;
}

export interface DlcComparisonCopy {
  edition: string;
  baseGame: string;
  dlcIncluded: string;
  verdict: string;
}

export interface HardwareRowCopy {
  tier: string;
  requirement: string;
  localMatch: string;
  note: string;
}

export interface PlatformRowCopy {
  os: string;
  runtime: string;
  installerStatus: string;
  sourceBuild: string;
}

export interface ScreenshotCardCopy {
  id: string;
  src: string;
  title: string;
  caption: string;
  viewLabel: string;
}

export interface FaqEntryCopy {
  question: string;
  answer: string;
}

export interface SiteCopy {
  skipToContent: string;
  navAriaLabel: string;
  nav: {
    universe: string;
    wall: string;
    radar: string;
    security: string;
    download: string;
    faq: string;
  };
  hero: {
    pill: string;
    title: string;
    tagline: string;
    summary: string;
    downloadCta: string;
    githubCta: string;
    honestyNote: string;
    vaultStatusLive: string;
    vaultStatusStatic: string;
    vaultStatusFallback: string;
    togglePause: string;
    toggleResume: string;
    openDoors: string;
    closeDoors: string;
    vaultAriaLabel: string;
  };
  universe: {
    kicker: string;
    title: string;
    lead: string;
    stores: StoreCapabilityCopy[];
  };
  wall: {
    kicker: string;
    title: string;
    lead: string;
    modes: {
      grid: string;
      list: string;
      timeline: string;
    };
    columns: {
      title: string;
      store: string;
      status: string;
      acquired: string;
    };
    sampleNotice: string;
  };
  radar: {
    kicker: string;
    title: string;
    lead: string;
    columns: {
      title: string;
      store: string;
      priceStatus: string;
      evidence: string;
    };
    rows: OfferExampleCopy[];
  };
  duplicates: {
    kicker: string;
    title: string;
    lead: string;
    items: DuplicateItemCopy[];
  };
  dlc: {
    kicker: string;
    title: string;
    lead: string;
    columns: {
      edition: string;
      baseGame: string;
      dlcIncluded: string;
      verdict: string;
    };
    rows: DlcComparisonCopy[];
  };
  hardware: {
    kicker: string;
    title: string;
    lead: string;
    latitudeTitle: string;
    latitudeBody: string;
    noFakeFpsNote: string;
    columns: {
      tier: string;
      requirement: string;
      localMatch: string;
      note: string;
    };
    rows: HardwareRowCopy[];
  };
  cinema: {
    kicker: string;
    title: string;
    lead: string;
    cacheTitle: string;
    cacheBody: string;
    muteTitle: string;
    muteBody: string;
    keyboardTitle: string;
    keyboardBody: string;
  };
  security: {
    kicker: string;
    title: string;
    lead: string;
    pillars: Array<{ title: string; body: string }>;
    sentinelHeading: string;
    checks: string[];
  };
  platforms: {
    kicker: string;
    title: string;
    lead: string;
    columns: {
      os: string;
      runtime: string;
      installerStatus: string;
      sourceBuild: string;
    };
    rows: PlatformRowCopy[];
  };
  screenshots: {
    kicker: string;
    title: string;
    lead: string;
    fallbackBadge: string;
    cards: ScreenshotCardCopy[];
  };
  video: {
    kicker: string;
    title: string;
    lead: string;
    posterTitle: string;
    posterBody: string;
    statusLabel: string;
    ctaLabel: string;
    audioNote: string;
  };
  download: {
    kicker: string;
    title: string;
    lead: string;
    releaseBadge: string;
    releaseTitle: string;
    releaseBody: string;
    releaseCta: string;
    sourceTitle: string;
    sourceBody: string;
    cliHeading: string;
  };
  faq: {
    kicker: string;
    title: string;
    lead: string;
    items: FaqEntryCopy[];
  };
  footer: {
    tagline: string;
    license: string;
    projectHeading: string;
    communityHeading: string;
    links: {
      repo: string;
      releases: string;
      issues: string;
      security: string;
      contributing: string;
      licenseFile: string;
    };
    bottomNote: string;
  };
}

export const TRANSLATIONS: Record<Locale, SiteCopy> = {
  en: {
    skipToContent: 'Skip to main content',
    navAriaLabel: 'Primary navigation',
    nav: {
      universe: 'Universe',
      wall: 'Game Wall',
      radar: 'Vault Radar',
      security: 'Security',
      download: 'Download',
      faq: 'FAQ',
    },
    hero: {
      pill: 'Project Aurora (formerly SteamFreeVault) | Pre-release v2.0.0-beta.1',
      title: 'Project Aurora',
      tagline: 'Your games. Your universe. Your intelligence.',
      summary:
        'A local-first desktop and CLI game vault written in Rust and Tauri v2. Track verified zero-price offers, unify your Steam, Epic, and GOG catalog, inspect hardware fit, and keep every credential inside your OS keyring.',
      downloadCta: 'Download pre-release (v2.0.0-beta.1)',
      githubCta: 'View source on GitHub',
      honestyNote:
        'Pre-release status: signed installers are staged on GitHub Releases as builds publish; full source builds work today on Windows, Linux, and macOS.',
      vaultStatusLive: '3D vault active (pauses automatically off-screen)',
      vaultStatusStatic: 'Static architectural view active',
      vaultStatusFallback: 'Static architectural fallback (WebGL unavailable)',
      togglePause: 'Pause 3D / Static mode',
      toggleResume: 'Enable 3D vault',
      openDoors: 'Open vault doors',
      closeDoors: 'Close vault doors',
      vaultAriaLabel: 'Interactive 3D architectural vault revealing a floating Game Wall',
    },
    universe: {
      kicker: 'Multi-store unification',
      title: 'Your entire gaming universe in one honest registry',
      lead: 'Every store adapter declares its real runtime capability through StoreCapabilityRegistry. Missing integrations are marked Unsupported instead of faking an active state.',
      stores: [
        {
          store: 'Steam',
          capability: 'Live discovery + Assisted Claim Queue',
          posture: 'AUTO_CLAIM_UNSUPPORTED',
          detail:
            'Official Steam Store API, OpenID loopback identity, and URL-guarded browser handoff. Automatic license claiming stays disabled because Valve offers no authorized public API for it.',
        },
        {
          store: 'Epic Games Store',
          capability: 'Free-offer discovery + Library index',
          posture: 'Read-only offer tracking',
          detail:
            'Tracks weekly zero-price giveaways and maps owned titles into the local SQLite catalog without asking for Epic account passwords.',
        },
        {
          store: 'GOG',
          capability: 'Catalog index + Giveaway radar',
          posture: 'Local metadata sync',
          detail:
            'Indexes DRM-free titles and surfaces verified promotional giveaways alongside Steam and Epic entries with consistent duplicate detection.',
        },
      ],
    },
    wall: {
      kicker: 'Interactive Game Wall',
      title: 'Inspect your library in Grid, List, or Timeline view',
      lead: 'Switch layout modes without losing filter context. Every numeric value uses tabular monospace figures for clean scanning across dense collections.',
      modes: {
        grid: 'Grid',
        list: 'List',
        timeline: 'Timeline',
      },
      columns: {
        title: 'Title',
        store: 'Store',
        status: 'Status',
        acquired: 'Recorded',
      },
      sampleNotice: 'Illustrative preview entries showing how Aurora formats local SQLite records.',
    },
    radar: {
      kicker: 'Vault Radar and Offer Intelligence',
      title: 'Verified PriceStatus and Offer Evidence before you click',
      lead: 'Vault Radar aggregates Steam Store API, GamerPower, IsThereAnyDeal, and curated RSS feeds. Only offers with an exactly-zero end price qualify as claimable.',
      columns: {
        title: 'Offer',
        store: 'Source',
        priceStatus: 'PriceStatus',
        evidence: 'Offer Evidence',
      },
      rows: [
        {
          title: 'Promotional 100% discount license',
          store: 'Steam Store API',
          priceStatus: 'VerifiedFree (0.00)',
          evidence: 'final_price = 0, discount_percent = 100, end timestamp confirmed',
          tone: 'verified',
        },
        {
          title: 'Weekly store giveaway',
          store: 'Epic + GamerPower',
          priceStatus: 'ManualClaimRequired',
          evidence: 'HTTPS allowlist matched; opens official store checkout in user browser',
          tone: 'warning',
        },
        {
          title: 'Paid bundle or unverified redirect',
          store: 'External feed',
          priceStatus: 'RejectedNonZero',
          evidence: 'Blocked by Claim Sentinel: non-zero price or disallowed URL scheme',
          tone: 'danger',
        },
      ],
    },
    duplicates: {
      kicker: 'Duplicate Intelligence',
      title: 'Cross-store and edition awareness before claiming',
      lead: 'Aurora normalizes titles across Steam, Epic, and GOG inside your local SQLite database so you can spot duplicates and edition overlaps immediately.',
      items: [
        {
          title: 'Control',
          stores: 'Owned on Epic | Listed on Steam',
          editionNote: 'Base edition already recorded in local vault (Epic)',
          action: 'Flagged as cross-store duplicate',
        },
        {
          title: 'Metro: Last Light',
          stores: 'Owned on GOG | Promo on Steam',
          editionNote: 'Complete Edition vs Standard Edition diff highlighted',
          action: 'Shows edition delta instead of hiding offer',
        },
        {
          title: 'Tomb Raider (2013)',
          stores: 'Owned on Steam | Giveaway on Epic',
          editionNote: 'Same normalized title across two storefronts',
          action: 'Marked Already Owned in Vault Radar',
        },
      ],
    },
    dlc: {
      kicker: 'DLC Guardian',
      title: 'Base-game and edition comparison without guesswork',
      lead: 'Promotional DLC drops are only useful when you own the required base game. DLC Guardian checks local ownership and compares edition contents side by side.',
      columns: {
        edition: 'Package / Edition',
        baseGame: 'Base game check',
        dlcIncluded: 'Included content',
        verdict: 'Guardian verdict',
      },
      rows: [
        {
          edition: 'Free Soundtrack / Expansion DLC',
          baseGame: 'Base AppID owned locally',
          dlcIncluded: '1 expansion package',
          verdict: 'Eligible for Assisted Claim Queue',
        },
        {
          edition: 'Standalone DLC Promo',
          baseGame: 'Base AppID missing from library',
          dlcIncluded: 'Requires base title purchase',
          verdict: 'Warned before opening store link',
        },
        {
          edition: 'Complete / GOTY Edition',
          baseGame: 'Base title owned; 3 DLCs missing',
          dlcIncluded: 'Base + 3 expansions',
          verdict: 'Highlights 3 net-new DLC items',
        },
      ],
    },
    hardware: {
      kicker: 'Hardware Lab',
      title: 'Transparent requirement matching with zero fake FPS claims',
      lead: 'Hardware Lab compares your detected CPU, RAM, and GPU metadata against published minimum and recommended store specs without inventing synthetic frame-rate predictions.',
      latitudeTitle: 'Built and profiled on everyday laptop hardware (Dell Latitude 5530)',
      latitudeBody:
        'Project Aurora is engineered to stay responsive on a Dell Latitude 5530 business laptop with integrated Intel Iris Xe graphics: native Rust core, Tauri v2 WebView instead of a heavy Electron runtime, lazy media loading, and automatic pause for off-screen 3D rendering.',
      noFakeFpsNote:
        'Honesty rule: Aurora reports spec-to-hardware match tiers (Meets Recommended, Meets Minimum, Below Minimum, Unknown) and never fabricates FPS numbers.',
      columns: {
        tier: 'Spec category',
        requirement: 'Published store spec',
        localMatch: 'Local detection',
        note: 'Transparent verdict',
      },
      rows: [
        {
          tier: 'Memory (RAM)',
          requirement: '8 GB minimum / 16 GB recommended',
          localMatch: '16 GB detected',
          note: 'Meets recommended memory',
        },
        {
          tier: 'Graphics (GPU)',
          requirement: 'DirectX 12 capable adapter',
          localMatch: 'Intel Iris Xe (integrated)',
          note: 'Meets minimum API; check shader load manually',
        },
        {
          tier: 'Storage',
          requirement: '12 GB free space',
          localMatch: '148 GB available',
          note: 'Sufficient free disk space',
        },
      ],
    },
    cinema: {
      kicker: 'Game Cinema',
      title: 'Calm theater exploration with a bounded local media cache',
      lead: 'Browse trailers, key art, and store metadata inside a distraction-free theater layout designed for quiet inspection.',
      cacheTitle: '1 GB LRU local media cache',
      cacheBody:
        'Artwork and preview media are cached locally with a strict 1 GB Least-Recently-Used cap so disk usage stays bounded and repeat browsing stays fast.',
      muteTitle: 'Zero autoplay sound',
      muteBody:
        'Media previews never play unsolicited audio. Playback starts muted or only on explicit user action.',
      keyboardTitle: 'Full keyboard control',
      keyboardBody:
        'Navigate items, open details, and exit theater view with standard keyboard shortcuts and visible focus outlines.',
    },
    security: {
      kicker: 'Privacy and Security',
      title: 'Claim Sentinel: 13 concrete checks and zero telemetry',
      lead: 'All data stays in a local SQLite database. Credentials live in your OS native keyring. External links pass strict SSRF and scheme validation before opening.',
      pillars: [
        {
          title: 'AUTO_CLAIM_UNSUPPORTED by design',
          body: 'Steam provides no authorized public API for automated license purchases. Aurora refuses to fake or automate store checkout and operates an Assisted Claim Queue instead.',
        },
        {
          title: 'OS native credential vault',
          body: 'Windows Credential Manager, macOS Keychain, and Linux Secret Service store tokens. Zero plaintext secrets are written to config files, backups, or logs.',
        },
        {
          title: 'Local SQLite and zero telemetry',
          body: 'Library history, offer cache, and preferences stay on your machine. No analytics beacons, no cloud account requirement, no background tracking.',
        },
        {
          title: 'SSRF and URL allowlist guard',
          body: 'Every outbound link passes sfv_core::url_guard::validate_external_url. Dangerous schemes like steam://install/ or steam://run/ and private network targets are rejected.',
        },
      ],
      sentinelHeading: 'Claim Sentinel 13-point verification checklist',
      checks: [
        'Verify final price is strictly 0.00 in target currency',
        'Reject trial weekends and temporary play-for-free loans',
        'Confirm 100% discount or explicit free-to-keep license type',
        'Validate HTTPS scheme and official storefront hostname allowlist',
        'Block private IP ranges, loopback redirects, and SSRF targets',
        'Block dangerous custom URI schemes (steam://install/, steam://run/)',
        'Confirm offer expiration timestamp has not passed',
        'Check local SQLite library for existing ownership or duplicates',
        'Verify base-game ownership before queueing standalone DLC',
        'Enforce AUTO_CLAIM_UNSUPPORTED guard against silent checkout',
        'Require explicit user confirmation before opening external browser',
        'Redact session tokens, cookies, and API keys from all diagnostics',
        'Record immutable local audit entry for every claim state transition',
      ],
    },
    platforms: {
      kicker: 'Cross-Platform Architecture',
      title: 'One Rust workspace across Windows, Linux, and macOS',
      lead: 'Desktop (Tauri v2) and headless CLI share the exact same Rust crates (sfv-core, sfv-storage, sfv-providers, sfv-auth, sfv-claims, sfv-scheduler).',
      columns: {
        os: 'Operating system',
        runtime: 'Desktop shell & keyring',
        installerStatus: 'Pre-release artifact status',
        sourceBuild: 'Build from source',
      },
      rows: [
        {
          os: 'Windows 10 / 11 (x64)',
          runtime: 'Tauri v2 + WebView2 + Credential Manager',
          installerStatus: 'v2.0.0-beta.1 via GitHub Releases (pre-release)',
          sourceBuild: 'Verified in CI (windows-latest)',
        },
        {
          os: 'Linux (x64)',
          runtime: 'Tauri v2 + WebKitGTK 4.1 + Secret Service',
          installerStatus: 'v2.0.0-beta.1 via GitHub Releases (pre-release)',
          sourceBuild: 'Verified in CI (ubuntu-22.04)',
        },
        {
          os: 'macOS (Apple Silicon / Intel)',
          runtime: 'Tauri v2 + WKWebView + macOS Keychain',
          installerStatus: 'Build from source (signed DMG pending)',
          sourceBuild: 'Supported via Rust + pnpm toolchain',
        },
      ],
    },
    screenshots: {
      kicker: 'Interface Gallery',
      title: 'Desktop screenshots and planned visual captures',
      lead: 'Images resolve from ./screenshots/ relative to the site root. Until final v2.0.0-beta.1 captures are published, each frame displays an honest architectural placeholder.',
      fallbackBadge: 'Capture staged for release',
      cards: [
        {
          id: 'wall',
          src: './screenshots/aurora-game-wall.png',
          title: 'Unified Game Wall',
          caption: 'Grid, List, and Timeline views with tabular metadata and store filters.',
          viewLabel: 'Desktop View 01',
        },
        {
          id: 'radar',
          src: './screenshots/aurora-vault-radar.png',
          title: 'Vault Radar and Offer Evidence',
          caption: 'PriceStatus verification rows and Claim Sentinel status badges.',
          viewLabel: 'Desktop View 02',
        },
        {
          id: 'cinema',
          src: './screenshots/aurora-game-cinema.png',
          title: 'Game Cinema and Hardware Lab',
          caption: 'Muted theater inspection backed by the 1 GB LRU local media cache.',
          viewLabel: 'Desktop View 03',
        },
      ],
    },
    video: {
      kicker: 'Product Video Preview',
      title: 'Walkthrough capture pipeline (zero autoplay sound)',
      lead: 'A silent, captioned product walkthrough is generated through the local BRAG capture pipeline. No video autoplays and no audio starts without your click.',
      posterTitle: 'Project Aurora v2.0.0-beta.1 Walkthrough',
      posterBody:
        'Covers multi-store discovery, Claim Sentinel checks, Game Wall layouts, and local SQLite persistence.',
      statusLabel: 'BRAG showcase asset slot (muted by default)',
      ctaLabel: 'Browse release assets on GitHub',
      audioNote: 'Zero autoplay audio policy: all media remains silent until explicitly unmuted.',
    },
    download: {
      kicker: 'Download and Build',
      title: 'Get Project Aurora v2.0.0-beta.1',
      lead: 'Download published pre-release builds from GitHub Releases or compile the desktop app and headless CLI directly from source.',
      releaseBadge: 'Pre-release v2.0.0-beta.1',
      releaseTitle: 'GitHub Releases (pre-release artifacts)',
      releaseBody:
        'All official release builds, SHA-256 checksums, and release notes are published exclusively on GitHub Releases. If an installer for your platform is not yet attached, use the source build commands below.',
      releaseCta: 'Open GitHub Releases',
      sourceTitle: 'Build from source (Desktop and CLI)',
      sourceBody:
        'Requires Rust stable (rustup), Node.js 24 LTS, and pnpm 12. On Linux install libwebkit2gtk-4.1-dev and libsecret-1-dev.',
      cliHeading: 'Source build commands',
    },
    faq: {
      kicker: 'Frequently Asked Questions',
      title: 'Straight answers on safety, Steam rules, and local data',
      lead: 'Clear technical facts without marketing spin.',
      items: [
        {
          question: 'Does Project Aurora auto-claim Steam games in the background?',
          answer:
            'No. Valve does not expose an authorized public API for automated store license claims. ClaimMode::AutoClaim is permanently disabled (AUTO_CLAIM_UNSUPPORTED). Aurora verifies the offer and opens the validated official store URL in your browser via the Assisted Claim Queue.',
        },
        {
          question: 'Is this safe to use with my Steam account?',
          answer:
            'Yes. Aurora never asks for your Steam password, never scrapes or replays private session cookies for silent purchases, and uses official Steam OpenID loopback when you choose to link identity. Every outbound URL is checked by sfv_core::url_guard before opening.',
        },
        {
          question: 'What data leaves my computer?',
          answer:
            'Only standard read-only API requests to configured offer providers (Steam Store API, GamerPower, IsThereAnyDeal, or RSS feeds you enable). There is zero telemetry, zero crash-reporting beacon, and no third-party cloud database.',
        },
        {
          question: 'Where is my library and settings data stored?',
          answer:
            'Everything is stored locally in an SQLite database inside your OS user data directory. Optional API keys or tokens are stored in Windows Credential Manager, macOS Keychain, or Linux Secret Service.',
        },
        {
          question: 'Is Project Aurora open source?',
          answer:
            'Yes. The full Rust workspace, Tauri v2 desktop app, CLI, and this website are licensed under the MIT License on GitHub.',
        },
      ],
    },
    footer: {
      tagline: 'Project Aurora (formerly SteamFreeVault): local-first game library and free offer intelligence.',
      license: 'Released under the MIT License. Zero telemetry. Local SQLite storage.',
      projectHeading: 'Project',
      communityHeading: 'Community and Safety',
      links: {
        repo: 'GitHub Repository',
        releases: 'GitHub Releases (v2.0.0-beta.1)',
        issues: 'Issue Tracker',
        security: 'Security Policy (SECURITY.md)',
        contributing: 'Architecture and Roadmap',
        licenseFile: 'MIT License',
      },
      bottomNote: 'Project Aurora is an independent open-source tool and is not affiliated with Valve, Epic Games, or GOG.',
    },
  },
  de: {
    skipToContent: 'Zum Hauptinhalt springen',
    navAriaLabel: 'Hauptnavigation',
    nav: {
      universe: 'Universum',
      wall: 'Game Wall',
      radar: 'Vault Radar',
      security: 'Sicherheit',
      download: 'Download',
      faq: 'FAQ',
    },
    hero: {
      pill: 'Project Aurora (ehemals SteamFreeVault) | Vorabversion v2.0.0-beta.1',
      title: 'Project Aurora',
      tagline: 'Deine Spiele. Dein Universum. Deine Intelligenz.',
      summary:
        'Ein lokaler Desktop- und CLI-Spieletresor in Rust und Tauri v2. Verfolge verifizierte Gratis-Angebote, vereine Steam, Epic und GOG, pruefe Hardware-Anforderungen und speichere Zugangsdaten ausschliesslich im OS-Schluesselbund.',
      downloadCta: 'Vorabversion laden (v2.0.0-beta.1)',
      githubCta: 'Quellcode auf GitHub',
      honestyNote:
        'Vorabversion: Signierte Installer erscheinen schrittweise unter GitHub Releases; der vollstaendige Quellcode-Build funktioniert heute unter Windows, Linux und macOS.',
      vaultStatusLive: '3D-Tresor aktiv (pausiert automatisch ausserhalb des Sichtfelds)',
      vaultStatusStatic: 'Statische Architektur-Ansicht aktiv',
      vaultStatusFallback: 'Statischer Architektur-Fallback (WebGL nicht verfuegbar)',
      togglePause: '3D pausieren / Statisch',
      toggleResume: '3D-Tresor aktivieren',
      openDoors: 'Tresortueren oeffnen',
      closeDoors: 'Tresortueren schliessen',
      vaultAriaLabel: 'Interaktiver 3D-Architektur-Tresor mit schwebender Game Wall',
    },
    universe: {
      kicker: 'Multi-Store-Vereinheitlichung',
      title: 'Dein gesamtes Spiele-Universum in einem ehrlichen Register',
      lead: 'Jeder Store-Adapter meldet seine reale Laufzeitfaehigkeit ueber StoreCapabilityRegistry. Fehlende Integrationen werden als Unsupported markiert und niemals vorgetaeuscht.',
      stores: [
        {
          store: 'Steam',
          capability: 'Live-Erkennung + Assisted Claim Queue',
          posture: 'AUTO_CLAIM_UNSUPPORTED',
          detail:
            'Offizielle Steam Store API, OpenID-Loopback-Anmeldung und URL-gepruefte Browser-Uebergabe. Automatisches Beanspruchen bleibt deaktiviert, da Valve keine autorisierte oeffentliche API anbietet.',
        },
        {
          store: 'Epic Games Store',
          capability: 'Gratis-Erkennung + Bibliotheksindex',
          posture: 'Nur-Lese-Angebotserfassung',
          detail:
            'Erfasst woechentliche Gratis-Aktionen und ordnet vorhandene Titel in der lokalen SQLite-Datenbank zu, ohne Epic-Passwoerter abzufragen.',
        },
        {
          store: 'GOG',
          capability: 'Katalogindex + Giveaway-Radar',
          posture: 'Lokale Metadaten-Synchronisation',
          detail:
            'Indiziert DRM-freie Titel und zeigt gepruefte Werbeaktionen zusammen mit Steam- und Epic-Eintraegen samt Duplikat-Erkennung an.',
        },
      ],
    },
    wall: {
      kicker: 'Interaktive Game Wall',
      title: 'Durchsuche deine Bibliothek als Raster, Liste oder Zeitachse',
      lead: 'Wechsle die Ansicht ohne Filterverlust. Alle Zahlenwerte nutzen tabellarische Monospace-Ziffern fuer ruhiges Lesen in grossen Sammlungen.',
      modes: {
        grid: 'Raster',
        list: 'Liste',
        timeline: 'Zeitachse',
      },
      columns: {
        title: 'Titel',
        store: 'Store',
        status: 'Status',
        acquired: 'Erfasst',
      },
      sampleNotice: 'Beispielhafte Vorschau, wie Aurora lokale SQLite-Eintraege strukturiert.',
    },
    radar: {
      kicker: 'Vault Radar und Angebotspruefung',
      title: 'Verifizierter PriceStatus und Angebotsnachweis vor dem Klick',
      lead: 'Vault Radar buendelt Steam Store API, GamerPower, IsThereAnyDeal und kuratierte RSS-Feeds. Nur Angebote mit exakt 0,00 Endpreis gelten als beanspruchbar.',
      columns: {
        title: 'Angebot',
        store: 'Quelle',
        priceStatus: 'PriceStatus',
        evidence: 'Angebotsnachweis',
      },
      rows: [
        {
          title: '100-%-Rabatt-Aktionslizenz',
          store: 'Steam Store API',
          priceStatus: 'VerifiedFree (0.00)',
          evidence: 'final_price = 0, discount_percent = 100, Endzeitpunkt bestaetigt',
          tone: 'verified',
        },
        {
          title: 'Woechentliches Store-Giveaway',
          store: 'Epic + GamerPower',
          priceStatus: 'ManualClaimRequired',
          evidence: 'HTTPS-Allowlist bestanden; oeffnet offiziellen Store im Browser',
          tone: 'warning',
        },
        {
          title: 'Kostenpflichtiges Paket oder unsichere Weiterleitung',
          store: 'Externer Feed',
          priceStatus: 'RejectedNonZero',
          evidence: 'Durch Claim Sentinel blockiert: Preis ueber 0 oder unzulaessiges URL-Schema',
          tone: 'danger',
        },
      ],
    },
    duplicates: {
      kicker: 'Duplikat-Intelligenz',
      title: 'Store-uebergreifende Duplikat- und Editionspruefung',
      lead: 'Aurora normalisiert Titel ueber Steam, Epic und GOG in deiner lokalen SQLite-Datenbank, damit du doppelte Eintraege und Editionsunterschiede sofort erkennst.',
      items: [
        {
          title: 'Control',
          stores: 'Im Besitz auf Epic | Gelistet auf Steam',
          editionNote: 'Basis-Edition bereits im lokalen Tresor erfasst (Epic)',
          action: 'Als Store-uebergreifendes Duplikat markiert',
        },
        {
          title: 'Metro: Last Light',
          stores: 'Im Besitz auf GOG | Aktion auf Steam',
          editionNote: 'Unterschied zwischen Complete Edition und Standard Edition hervorgehoben',
          action: 'Zeigt Editions-Delta statt das Angebot zu verstecken',
        },
        {
          title: 'Tomb Raider (2013)',
          stores: 'Im Besitz auf Steam | Aktion auf Epic',
          editionNote: 'Identischer normalisierter Titel auf zwei Plattformen',
          action: 'Im Vault Radar als Bereits vorhanden markiert',
        },
      ],
    },
    dlc: {
      kicker: 'DLC Guardian',
      title: 'Basisspiel- und Editionsvergleich ohne Rätselraten',
      lead: 'Gratis-DLCs helfen nur, wenn das benoetigte Basisspiel vorhanden ist. DLC Guardian prueft den lokalen Besitz und vergleicht Editionen direkt.',
      columns: {
        edition: 'Paket / Edition',
        baseGame: 'Basisspiel-Pruefung',
        dlcIncluded: 'Enthaltene Inhalte',
        verdict: 'Guardian-Urteil',
      },
      rows: [
        {
          edition: 'Gratis-Soundtrack / Erweiterungs-DLC',
          baseGame: 'Basis-AppID lokal vorhanden',
          dlcIncluded: '1 Erweiterungspaket',
          verdict: 'Bereit fuer Assisted Claim Queue',
        },
        {
          edition: 'Eigenstaendige DLC-Aktion',
          baseGame: 'Basis-AppID fehlt in Bibliothek',
          dlcIncluded: 'Erfordert Basisspiel',
          verdict: 'Warnung vor dem Oeffnen des Store-Links',
        },
        {
          edition: 'Complete / GOTY Edition',
          baseGame: 'Basisspiel vorhanden; 3 DLCs fehlen',
          dlcIncluded: 'Basis + 3 Erweiterungen',
          verdict: 'Hebt 3 zusaetzliche DLC-Eintraege hervor',
        },
      ],
    },
    hardware: {
      kicker: 'Hardware Lab',
      title: 'Transparente Anforderungspruefung ohne erfundene FPS-Werte',
      lead: 'Hardware Lab vergleicht erkannte CPU-, RAM- und GPU-Metadaten mit offiziellen Mindest- und Empfehlungsangaben, ohne synthetische Bildraten zu erfinden.',
      latitudeTitle: 'Entwickelt und profiliert auf Alltagshardware (Dell Latitude 5530)',
      latitudeBody:
        'Project Aurora ist darauf ausgelegt, auf einem Dell Latitude 5530 Business-Notebook mit integrierter Intel Iris Xe Grafik ruhig zu laufen: nativer Rust-Kern, Tauri v2 WebView statt schwerer Electron-Laufzeit, bedarfsgerechtes Medienladen und automatische Pause fuer 3D ausserhalb des Sichtfelds.',
      noFakeFpsNote:
        'Ehrlichkeitsregel: Aurora meldet klare Abgleichstufen (Empfohlen erfuellt, Minimum erfuellt, Unter Minimum, Unbekannt) und erfindet niemals FPS-Zahlen.',
      columns: {
        tier: 'Kategorie',
        requirement: 'Offizielle Store-Angabe',
        localMatch: 'Lokale Erkennung',
        note: 'Transparentes Ergebnis',
      },
      rows: [
        {
          tier: 'Arbeitsspeicher (RAM)',
          requirement: '8 GB Minimum / 16 GB empfohlen',
          localMatch: '16 GB erkannt',
          note: 'Empfohlener Speicher erfuellt',
        },
        {
          tier: 'Grafik (GPU)',
          requirement: 'DirectX-12-faehiger Adapter',
          localMatch: 'Intel Iris Xe (integriert)',
          note: 'API-Minimum erfuellt; Shader-Last manuell pruefen',
        },
        {
          tier: 'Speicherplatz',
          requirement: '12 GB freier Platz',
          localMatch: '148 GB verfuegbar',
          note: 'Ausreichend freier Speicherplatz',
        },
      ],
    },
    cinema: {
      kicker: 'Game Cinema',
      title: 'Ruhige Theater-Ansicht mit begrenztem lokalem Medien-Cache',
      lead: 'Erkunde Trailer, Artworks und Store-Metadaten in einer klaren Theater-Ansicht ohne Ablenkung.',
      cacheTitle: '1 GB LRU lokaler Medien-Cache',
      cacheBody:
        'Cover und Vorschauen werden lokal mit einer festen Obergrenze von 1 GB (Least-Recently-Used) zwischengespeichert, damit der Speicherbedarf begrenzt bleibt.',
      muteTitle: 'Kein Autoplay-Ton',
      muteBody:
        'Medien spielen niemals ungefragt Ton ab. Jede Wiedergabe startet stumm oder erst nach expliziter Nutzeraktion.',
      keyboardTitle: 'Vollstaendige Tastatursteuerung',
      keyboardBody:
        'Wechsle Titel, oeffne Details und verlasse die Ansicht mit Standard-Tastaturkuerzeln und gut sichtbaren Fokusrahmen.',
    },
    security: {
      kicker: 'Datenschutz und Sicherheit',
      title: 'Claim Sentinel: 13 konkrete Pruefungen und null Telemetrie',
      lead: 'Alle Daten bleiben in einer lokalen SQLite-Datenbank. Zugangsdaten liegen im OS-Schluesselbund. Jeder externe Link durchlaeuft vor dem Oeffnen eine strenge SSRF- und Schema-Pruefung.',
      pillars: [
        {
          title: 'AUTO_CLAIM_UNSUPPORTED ab Werk',
          body: 'Steam bietet keine autorisierte oeffentliche API fuer automatische Lizenzkaeufe. Aurora automatisiert keinen Store-Checkout und nutzt stattdessen eine Assisted Claim Queue.',
        },
        {
          title: 'Nativer OS-Schluesselbund',
          body: 'Windows Credential Manager, macOS Keychain und Linux Secret Service speichern Tokens. Keine Klartext-Geheimnisse in Konfigurationsdateien, Backups oder Logs.',
        },
        {
          title: 'Lokales SQLite und null Telemetrie',
          body: 'Bibliothek, Angebots-Cache und Einstellungen bleiben lokal auf deinem Geraet. Keine Analyse-Beacons, kein Cloud-Konto, kein Hintergrund-Tracking.',
        },
        {
          title: 'SSRF- und URL-Allowlist-Schutz',
          body: 'Jeder ausgehende Link durchlaeuft sfv_core::url_guard::validate_external_url. Gefaehrliche Schemata wie steam://install/ oder steam://run/ sowie private Netzziele werden blockiert.',
        },
      ],
      sentinelHeading: 'Claim Sentinel: 13-Punkte-Pruefliste',
      checks: [
        'Endpreis muss in der Zielwaehrung exakt 0,00 betragen',
        'Testwochenenden und zeitlich begrenzte Leihaktionen ablehnen',
        '100-%-Rabatt oder dauerhafte Free-to-Keep-Lizenz bestaetigen',
        'HTTPS-Schema und offizielle Store-Hostnamen-Allowlist pruefen',
        'Private IP-Bereiche, Loopback-Weiterleitungen und SSRF-Ziele blockieren',
        'Gefaehrliche URI-Schemata (steam://install/, steam://run/) blockieren',
        'Ablaufzeitpunkt des Angebots auf Gueltigkeit pruefen',
        'Lokale SQLite-Bibliothek auf vorhandenen Besitz und Duplikate pruefen',
        'Basisspiel-Besitz vor dem Einreihen eigenstaendiger DLCs verifizieren',
        'AUTO_CLAIM_UNSUPPORTED-Schutz gegen stillen Checkout durchsetzen',
        'Explizite Nutzerbestaetigung vor dem Oeffnen des Browsers verlangen',
        'Session-Tokens, Cookies und API-Schluessel aus jeder Diagnose entfernen',
        'Unveraenderlichen lokalen Audit-Eintrag fuer jeden Statuswechsel schreiben',
      ],
    },
    platforms: {
      kicker: 'Plattformuebergreifende Architektur',
      title: 'Ein Rust-Workspace fuer Windows, Linux und macOS',
      lead: 'Desktop (Tauri v2) und Headless-CLI teilen exakt dieselben Rust-Crates (sfv-core, sfv-storage, sfv-providers, sfv-auth, sfv-claims, sfv-scheduler).',
      columns: {
        os: 'Betriebssystem',
        runtime: 'Desktop-Shell & Schluesselbund',
        installerStatus: 'Vorabversions-Artefaktstatus',
        sourceBuild: 'Quellcode-Build',
      },
      rows: [
        {
          os: 'Windows 10 / 11 (x64)',
          runtime: 'Tauri v2 + WebView2 + Credential Manager',
          installerStatus: 'v2.0.0-beta.1 ueber GitHub Releases (Vorabversion)',
          sourceBuild: 'In CI verifiziert (windows-latest)',
        },
        {
          os: 'Linux (x64)',
          runtime: 'Tauri v2 + WebKitGTK 4.1 + Secret Service',
          installerStatus: 'v2.0.0-beta.1 ueber GitHub Releases (Vorabversion)',
          sourceBuild: 'In CI verifiziert (ubuntu-22.04)',
        },
        {
          os: 'macOS (Apple Silicon / Intel)',
          runtime: 'Tauri v2 + WKWebView + macOS Keychain',
          installerStatus: 'Quellcode-Build (signiertes DMG ausstehend)',
          sourceBuild: 'Unterstuetzt ueber Rust + pnpm Toolchain',
        },
      ],
    },
    screenshots: {
      kicker: 'Oberflaechen-Galerie',
      title: 'Desktop-Screenshots und geplante Aufnahmen',
      lead: 'Bilder werden relativ ueber ./screenshots/ geladen. Bis die finalen v2.0.0-beta.1-Aufnahmen bereitstehen, zeigt jede Karte einen ehrlichen Architektur-Platzhalter.',
      fallbackBadge: 'Aufnahme fuer Release vorbereitet',
      cards: [
        {
          id: 'wall',
          src: './screenshots/aurora-game-wall.png',
          title: 'Vereinheitlichte Game Wall',
          caption: 'Raster-, Listen- und Zeitachsen-Ansicht mit tabellarischen Metadaten und Store-Filtern.',
          viewLabel: 'Desktop-Ansicht 01',
        },
        {
          id: 'radar',
          src: './screenshots/aurora-vault-radar.png',
          title: 'Vault Radar und Angebotsnachweise',
          caption: 'PriceStatus-Pruefzeilen und Claim-Sentinel-Statusmarkierungen.',
          viewLabel: 'Desktop-Ansicht 02',
        },
        {
          id: 'cinema',
          src: './screenshots/aurora-game-cinema.png',
          title: 'Game Cinema und Hardware Lab',
          caption: 'Stumme Theater-Ansicht mit lokalem 1-GB-LRU-Medien-Cache.',
          viewLabel: 'Desktop-Ansicht 03',
        },
      ],
    },
    video: {
      kicker: 'Produktvideo-Vorschau',
      title: 'Walkthrough-Pipeline (kein Autoplay-Ton)',
      lead: 'Ein stummes, untertiteltes Produktvideo wird ueber die lokale BRAG-Aufnahme-Pipeline erstellt. Kein Video startet automatisch mit Ton.',
      posterTitle: 'Project Aurora v2.0.0-beta.1 Rundgang',
      posterBody:
        'Zeigt Multi-Store-Erkennung, Claim-Sentinel-Pruefungen, Game-Wall-Layouts und lokale SQLite-Speicherung.',
      statusLabel: 'BRAG-Showcase-Platzhalter (standardmaessig stumm)',
      ctaLabel: 'Release-Artefakte auf GitHub ansehen',
      audioNote: 'Kein Autoplay-Ton: Alle Medien bleiben stumm, bis du aktiv den Ton einschaltest.',
    },
    download: {
      kicker: 'Download und Build',
      title: 'Project Aurora v2.0.0-beta.1 erhalten',
      lead: 'Lade veroeffentlichte Vorabversionen ueber GitHub Releases herunter oder kompiliere Desktop-App und CLI direkt aus dem Quellcode.',
      releaseBadge: 'Vorabversion v2.0.0-beta.1',
      releaseTitle: 'GitHub Releases (Vorabversions-Artefakte)',
      releaseBody:
        'Alle offiziellen Builds, SHA-256-Pruefsummen und Release Notes erscheinen ausschliesslich auf GitHub Releases. Falls fuer dein System noch kein Installer anhaengt, nutze die Quellcode-Befehle.',
      releaseCta: 'GitHub Releases oeffnen',
      sourceTitle: 'Aus dem Quellcode bauen (Desktop und CLI)',
      sourceBody:
        'Benoetigt Rust stable (rustup), Node.js 24 LTS und pnpm 12. Unter Linux zusaetzlich libwebkit2gtk-4.1-dev und libsecret-1-dev installieren.',
      cliHeading: 'Befehle fuer den Quellcode-Build',
    },
    faq: {
      kicker: 'Haeufige Fragen',
      title: 'Klare Antworten zu Sicherheit, Steam-Regeln und lokalen Daten',
      lead: 'Technische Fakten ohne Marketing-Floskeln.',
      items: [
        {
          question: 'Beansprucht Project Aurora Steam-Spiele automatisch im Hintergrund?',
          answer:
            'Nein. Valve bietet keine autorisierte oeffentliche API fuer automatische Lizenzkaeufe. ClaimMode::AutoClaim ist dauerhaft deaktiviert (AUTO_CLAIM_UNSUPPORTED). Aurora prueft das Angebot und oeffnet die validierte offizielle Store-URL ueber die Assisted Claim Queue im Browser.',
        },
        {
          question: 'Ist die Nutzung fuer mein Steam-Konto sicher?',
          answer:
            'Ja. Aurora fragt niemals nach deinem Steam-Passwort, nutzt keine automatisierten Kauf-Skripte und verwendet offizielles Steam-OpenID-Loopback, falls du eine Identitaet verknuepfst. Jeder ausgehende Link wird durch sfv_core::url_guard geprueft.',
        },
        {
          question: 'Welche Daten verlassen meinen Computer?',
          answer:
            'Nur regulaere Lese-Anfragen an konfigurierte Angebotsquellen (Steam Store API, GamerPower, IsThereAnyDeal oder aktivierte RSS-Feeds). Es gibt null Telemetrie, keine Analyse-Beacons und keine Cloud-Datenbank.',
        },
        {
          question: 'Wo werden Bibliothek und Einstellungen gespeichert?',
          answer:
            'Alle Daten liegen lokal in einer SQLite-Datenbank in deinem OS-Nutzerverzeichnis. Optionale API-Schluessel oder Tokens liegen im Windows Credential Manager, macOS Keychain oder Linux Secret Service.',
        },
        {
          question: 'Ist Project Aurora Open Source?',
          answer:
            'Ja. Der gesamte Rust-Workspace, die Tauri-v2-Desktop-App, die CLI und diese Website stehen unter der MIT-Lizenz auf GitHub.',
        },
      ],
    },
    footer: {
      tagline: 'Project Aurora (ehemals SteamFreeVault): lokale Spielebibliothek und Gratis-Angebotspruefung.',
      license: 'Veroeffentlicht unter der MIT-Lizenz. Null Telemetrie. Lokale SQLite-Speicherung.',
      projectHeading: 'Projekt',
      communityHeading: 'Community und Sicherheit',
      links: {
        repo: 'GitHub-Repository',
        releases: 'GitHub Releases (v2.0.0-beta.1)',
        issues: 'Issue-Tracker',
        security: 'Sicherheitsrichtlinie (SECURITY.md)',
        contributing: 'Architektur und Roadmap',
        licenseFile: 'MIT-Lizenz',
      },
      bottomNote: 'Project Aurora ist ein unabhaengiges Open-Source-Projekt ohne Verbindung zu Valve, Epic Games oder GOG.',
    },
  },
};
