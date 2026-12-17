import { AbsoluteFill, interpolate, spring, useCurrentFrame } from "remotion";
import React from "react";

type SourceCard = {
  name: string;
  note: string;
};

const LIVE_SOURCES: SourceCard[] = [
  { name: "Steam Store", note: "Store search API" },
  { name: "IsThereAnyDeal v2", note: "Price history lookups" },
  { name: "GamerPower", note: "Giveaways, Steam filter" },
];

const REGISTERED_ADAPTERS = ["Epic", "GOG", "Amazon", "itch.io", "IndieGala"];

const GUARD_ROWS: Array<{ copy: string; verdict: string }> = [
  { copy: "Steam OpenID with local loopback callback", verdict: "VERIFIED" },
  { copy: "Unvalidated URL block (steam://install/)", verdict: "PROTECTED" },
  { copy: "SQLite in WAL mode, atomic online backups", verdict: "VERIFIED" },
];

// Timeline at 30 fps over 600 frames (20 s):
// scene 1 hook 0-90, scene 2 discovery 90-240, scene 3 guardrails 240-420, scene 4 outro 420-600.
export const Composition = () => {
  const frame = useCurrentFrame();

  const s1Opacity = interpolate(frame, [0, 15, 75, 90], [0, 1, 1, 0]);
  const s1Scale = spring({ frame, fps: 30, config: { damping: 12 } });

  const s2Opacity = interpolate(frame, [90, 105, 225, 240], [0, 1, 1, 0]);
  const s3Opacity = interpolate(frame, [240, 255, 405, 420], [0, 1, 1, 0]);
  const s3Scale = spring({ frame: frame - 240, fps: 30, config: { damping: 14 } });
  const s4Opacity = interpolate(frame, [420, 435, 585, 600], [0, 1, 1, 1]);

  return (
    <AbsoluteFill className="stage">
      <div className="grid-backdrop" />

      {frame < 90 && (
        <AbsoluteFill className="scene" style={{ opacity: s1Opacity, transform: `scale(${s1Scale})` }}>
          <div className="pill">Rust and Tauri v2</div>
          <h1 className="hook">NEVER MISS A FREE STEAM GAME.</h1>
          <p className="hook-sub">
            Credentials in the OS keyring. Live Steam discovery. Assisted claims with a hard URL guard.
          </p>
        </AbsoluteFill>
      )}

      {frame >= 90 && frame < 240 && (
        <AbsoluteFill className="scene scene-wide" style={{ opacity: s2Opacity }}>
          <span className="eyebrow">Live discovery sources</span>
          <h2 className="scene-title">Three Steam Sources, No Invented Coverage</h2>
          <div className="card-grid">
            {LIVE_SOURCES.map((source, index) => {
              const delay = 90 + index * 15;
              const cardOpacity = interpolate(frame, [delay, delay + 15], [0, 1], {
                extrapolateLeft: "clamp",
                extrapolateRight: "clamp",
              });
              return (
                <div key={source.name} className="card" style={{ opacity: cardOpacity }}>
                  <div className="card-head">
                    <span className="card-mark" aria-hidden="true">
                      ◆
                    </span>
                    <span className="badge-live">Live</span>
                  </div>
                  <div>
                    <h3 className="card-title">{source.name}</h3>
                    <p className="card-note">{source.note}</p>
                  </div>
                </div>
              );
            })}
          </div>
          <div className="adapter-row">
            <span className="adapter-label">Registered adapters, still unsupported</span>
            {REGISTERED_ADAPTERS.map((store) => (
              <span key={store} className="adapter-chip">
                {store}
              </span>
            ))}
          </div>
        </AbsoluteFill>
      )}

      {frame >= 240 && frame < 420 && (
        <AbsoluteFill className="scene" style={{ opacity: s3Opacity }}>
          <div className="guard-panel" style={{ transform: `scale(${s3Scale})` }}>
            <div className="guard-glow" />
            <div className="guard-head">
              <div className="guard-icon" aria-hidden="true">
                ◆
              </div>
              <div>
                <h2 className="guard-title">OS Keyring Vault and URL Guard</h2>
                <p className="guard-sub">
                  No plaintext secrets. Every external link runs through sfv_core::url_guard.
                </p>
              </div>
            </div>
            <div className="guard-list">
              {GUARD_ROWS.map((row) => (
                <div key={row.copy} className="guard-row">
                  <span className="guard-copy">{row.copy}</span>
                  <span className="guard-verdict">{row.verdict}</span>
                </div>
              ))}
            </div>
          </div>
        </AbsoluteFill>
      )}

      {frame >= 420 && (
        <AbsoluteFill className="scene" style={{ opacity: s4Opacity }}>
          <div className="outro-mark" aria-hidden="true">
            ◆
          </div>
          <h1 className="outro-title">SteamFreeVault v1.0.0</h1>
          <p className="outro-sub">
            Open source. Steam free games, an OS-backed credential vault and an assisted claim flow that never fakes a
            success.
          </p>
          <div className="outro-badge">
            <span aria-hidden="true">→</span>
            <span>github.com/mertgoevse-wq/SteamFreeVault</span>
          </div>
        </AbsoluteFill>
      )}
    </AbsoluteFill>
  );
};
