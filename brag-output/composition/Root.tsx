import { AbsoluteFill, interpolate, spring, useCurrentFrame } from "remotion";
import React from "react";

interface SceneDef {
  id: string;
  tag: string;
  title: string;
  subtitle: string;
  bullets: string[];
}

// Nine truthful scenes over 1350 frames (45 s at 30 fps; 150 frames / 5 s per scene).
const SCENES: SceneDef[] = [
  {
    id: "brand",
    tag: "Project Aurora v2.0.0-beta.1",
    title: "AURORA",
    subtitle: "Your games. Your universe. Your intelligence.",
    bullets: [
      "Rust workspace + Tauri v2 + React 19 + SQLite WAL",
      "Shared desktop and headless aurora CLI core",
      "Local-first architecture with zero telemetry",
    ],
  },
  {
    id: "stores",
    tag: "Universal Store Connectors",
    title: "Multi-Store Unification, Honest Capabilities",
    subtitle: "Nine registered providers isolated by Store Doctor.",
    bullets: [
      "Live discovery: Steam Store, Epic Games Store, GOG, GamerPower, ITAD, RSS",
      "Honest capability matrix across 11 store capabilities",
      "Amazon, itch.io, IndieGala and future targets never fabricate data",
    ],
  },
  {
    id: "game-wall",
    tag: "Universal Game Wall 2.0",
    title: "Seven Views, Virtualized to 50,000 Games",
    subtitle: "Cinematic Grid, Compact, List, Cover, Poster, Timeline, Collections.",
    bullets: [
      "Rich filters for store, account, OS, hardware fit, DLC, DRM-free, play state",
      "Multi-select batch editing with reversible undo stack",
      "DOM virtualization verified under 120 rendered items at 50,000 entries",
    ],
  },
  {
    id: "radar",
    tag: "Vault Radar and Offer Intelligence",
    title: "Typed PriceStatus and Offer Evidence",
    subtitle: "A missing price is never treated as free.",
    bullets: [
      "Exact integer minor-unit pricing with zero floating-point math",
      "Ten radar lenses plus Deadline Intelligence and Notification Center",
      "Transparent source, verification timestamp, and missing-field disclosure",
    ],
  },
  {
    id: "dup-dlc",
    tag: "Duplicate Intelligence and DLC Guardian",
    title: "Cross-Store Clarity and Safe DLC Checks",
    subtitle: "GameDNA identity graph with reversible manual overrides.",
    bullets: [
      "Seven duplicate warning levels across stores, accounts, and editions",
      "Same-store and same-account base-game verification for DLCs",
      "Factual Standard, Deluxe, Complete, and Ultimate edition comparison",
    ],
  },
  {
    id: "bundles-hw",
    tag: "Bundle Intelligence and Hardware Lab",
    title: "Real Value Math, Zero Fabricated FPS",
    subtitle: "Built for real laptops including Dell Latitude 5530 (i5-1245U / Iris Xe).",
    bullets: [
      "Effective price per missing game computed only from known prices",
      "Dedicated VRAM kept separate from shared system memory",
      "Linux native vs compatibility layer states with multi-PC profiles",
    ],
  },
  {
    id: "cinema-playnext",
    tag: "Game Cinema and PlayNext Studio",
    title: "Calm Exploration, Intentional Play",
    subtitle: "Theater Mode with zero autoplay audio and a 1 GiB LRU media cache.",
    bullets: [
      "MIME and magic-byte validated local cache with manual clear control",
      "PlayNext recommends owned games by session length (15m to 2h+) and mood",
      "Local Game Journal with Markdown, JSON, CSV exports and Year in Gaming",
    ],
  },
  {
    id: "security",
    tag: "Claim Sentinel and Privacy",
    title: "13 Safety Checks Before Every Action",
    subtitle: "Unsupported AutoClaim remains permanently disabled.",
    bullets: [
      "OS keyring credential storage (Windows, macOS Keychain, Linux Secret Service)",
      "SSRF, DNS rebinding, redirect, and 4 MiB response caps on every fetch",
      "Atomic SQLite backups with secrets excluded from plaintext exports",
    ],
  },
  {
    id: "outro",
    tag: "Open Source MIT License",
    title: "AURORA",
    subtitle: "github.com/mertgoevse-wq/SteamFreeVault",
    bullets: [
      "Windows, Linux, and macOS architecture",
      "173 Rust workspace tests, 4 Tauri tests, 62 Vitest tests, 56 Playwright tests",
      "96 WCAG AA contrast checks passed across 8 themes",
    ],
  },
];

const SceneCard: React.FC<{ scene: SceneDef; localFrame: number; vertical?: boolean }> = ({
  scene,
  localFrame,
  vertical = false,
}) => {
  const opacity = interpolate(localFrame, [0, 14, 136, 150], [0, 1, 1, 0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const scale = spring({ frame: localFrame, fps: 30, config: { damping: 16 } });

  return (
    <AbsoluteFill
      className="scene"
      style={{
        opacity,
        transform: `scale(${0.96 + scale * 0.04})`,
        padding: vertical ? "140px 72px" : "80px 120px",
      }}
    >
      <div className="pill">{scene.tag}</div>
      <h1 className="hook" style={{ fontSize: vertical ? 72 : 84, textAlign: "center" }}>
        {scene.title}
      </h1>
      <p className="hook-sub" style={{ fontSize: vertical ? 32 : 30, maxWidth: 1120 }}>
        {scene.subtitle}
      </p>
      <div
        className="card-grid"
        style={{
          marginTop: 40,
          gridTemplateColumns: vertical ? "1fr" : "repeat(3, minmax(0, 1fr))",
          width: "100%",
          maxWidth: vertical ? 920 : 1480,
        }}
      >
        {scene.bullets.map((line, i) => {
          const itemOpacity = interpolate(localFrame, [16 + i * 10, 30 + i * 10], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          });
          return (
            <div key={line} className="card" style={{ opacity: itemOpacity }}>
              <div className="card-head">
                <span className="card-mark" aria-hidden="true">
                  0{i + 1}
                </span>
                <span className="badge-live">Verified</span>
              </div>
              <p className="card-note" style={{ fontSize: vertical ? 26 : 22, lineHeight: 1.45 }}>
                {line}
              </p>
            </div>
          );
        })}
      </div>
    </AbsoluteFill>
  );
};

export const Composition: React.FC = () => {
  const frame = useCurrentFrame();
  const sceneIndex = Math.min(SCENES.length - 1, Math.floor(frame / 150));
  const localFrame = frame - sceneIndex * 150;
  return (
    <AbsoluteFill className="stage">
      <div className="grid-backdrop" />
      <SceneCard scene={SCENES[sceneIndex]} localFrame={localFrame} />
    </AbsoluteFill>
  );
};

export const TeaserComposition: React.FC = () => {
  const frame = useCurrentFrame();
  const picks = [SCENES[0], SCENES[2], SCENES[8]];
  const idx = Math.min(picks.length - 1, Math.floor(frame / 150));
  return (
    <AbsoluteFill className="stage">
      <div className="grid-backdrop" />
      <SceneCard scene={picks[idx]} localFrame={frame - idx * 150} />
    </AbsoluteFill>
  );
};

export const VerticalComposition: React.FC = () => {
  const frame = useCurrentFrame();
  const picks = [SCENES[0], SCENES[2], SCENES[8]];
  const idx = Math.min(picks.length - 1, Math.floor(frame / 150));
  return (
    <AbsoluteFill className="stage">
      <div className="grid-backdrop" />
      <SceneCard scene={picks[idx]} localFrame={frame - idx * 150} vertical />
    </AbsoluteFill>
  );
};
