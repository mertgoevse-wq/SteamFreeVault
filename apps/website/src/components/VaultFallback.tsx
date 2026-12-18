interface VaultFallbackProps {
  doorsOpen: boolean;
  ariaLabel: string;
}

export function VaultFallback({ doorsOpen, ariaLabel }: VaultFallbackProps) {
  const leftOffset = doorsOpen ? -76 : -14;
  const rightOffset = doorsOpen ? 76 : 14;

  return (
    <div className="vault-stage__fallback" data-testid="vault-fallback" role="img" aria-label={ariaLabel}>
      <svg viewBox="0 0 640 360" fill="none" xmlns="http://www.w3.org/2000/svg">
        <rect x="8" y="8" width="624" height="344" rx="10" fill="#0A0D12" stroke="#1E293B" strokeWidth="1.5" />

        {/* Architectural vault chamber frame */}
        <rect x="52" y="34" width="536" height="292" rx="6" fill="#0E131B" stroke="#223044" strokeWidth="1.2" />
        <line x1="52" y1="74" x2="588" y2="74" stroke="#1B2638" strokeWidth="1" />
        <line x1="52" y1="286" x2="588" y2="286" stroke="#1B2638" strokeWidth="1" />

        {/* Spatial floating Game Wall tiles inside chamber */}
        <g opacity={doorsOpen ? '1' : '0.45'}>
          <rect x="176" y="96" width="84" height="62" rx="5" fill="#11161F" stroke="#2DD4BF" strokeWidth="1.2" />
          <rect x="188" y="110" width="44" height="6" rx="2" fill="#F0F4F8" />
          <rect x="188" y="124" width="58" height="4" rx="2" fill="#7B8EA3" />
          <rect x="188" y="138" width="32" height="10" rx="3" fill="#10B981" />

          <rect x="278" y="96" width="84" height="62" rx="5" fill="#171E2B" stroke="#10B981" strokeWidth="1.4" />
          <rect x="290" y="110" width="52" height="6" rx="2" fill="#F0F4F8" />
          <rect x="290" y="124" width="40" height="4" rx="2" fill="#A3B3C6" />
          <rect x="290" y="138" width="38" height="10" rx="3" fill="#2DD4BF" />

          <rect x="380" y="96" width="84" height="62" rx="5" fill="#11161F" stroke="#2DD4BF" strokeWidth="1.2" />
          <rect x="392" y="110" width="48" height="6" rx="2" fill="#F0F4F8" />
          <rect x="392" y="124" width="56" height="4" rx="2" fill="#7B8EA3" />
          <rect x="392" y="138" width="30" height="10" rx="3" fill="#10B981" />

          <rect x="176" y="176" width="84" height="62" rx="5" fill="#11161F" stroke="#334155" strokeWidth="1.2" />
          <rect x="188" y="190" width="46" height="6" rx="2" fill="#F0F4F8" />
          <rect x="188" y="204" width="50" height="4" rx="2" fill="#7B8EA3" />
          <rect x="188" y="218" width="36" height="10" rx="3" fill="#2DD4BF" />

          <rect x="278" y="176" width="84" height="62" rx="5" fill="#11161F" stroke="#2DD4BF" strokeWidth="1.2" />
          <rect x="290" y="190" width="50" height="6" rx="2" fill="#F0F4F8" />
          <rect x="290" y="204" width="46" height="4" rx="2" fill="#7B8EA3" />
          <rect x="290" y="218" width="32" height="10" rx="3" fill="#10B981" />

          <rect x="380" y="176" width="84" height="62" rx="5" fill="#11161F" stroke="#334155" strokeWidth="1.2" />
          <rect x="392" y="190" width="42" height="6" rx="2" fill="#F0F4F8" />
          <rect x="392" y="204" width="54" height="4" rx="2" fill="#7B8EA3" />
          <rect x="392" y="218" width="34" height="10" rx="3" fill="#10B981" />
        </g>

        {/* Polar-light vertical refraction seam */}
        <line x1="320" y1="42" x2="320" y2="318" stroke="#10B981" strokeWidth="1.5" strokeOpacity="0.65" />

        {/* Left obsidian vault door */}
        <g style={{ transform: `translateX(${leftOffset}px)`, transition: 'transform 240ms cubic-bezier(0.22, 1, 0.36, 1)' }}>
          <rect x="116" y="48" width="200" height="264" rx="4" fill="#11161F" stroke="#334155" strokeWidth="1.5" />
          <rect x="132" y="64" width="168" height="232" rx="3" fill="#171E2B" stroke="#263244" strokeWidth="1" />
          <line x1="312" y1="54" x2="312" y2="306" stroke="#2DD4BF" strokeWidth="2" />
          <circle cx="294" cy="180" r="5" fill="#0A0D12" stroke="#2DD4BF" strokeWidth="1.5" />
        </g>

        {/* Right obsidian vault door */}
        <g style={{ transform: `translateX(${rightOffset}px)`, transition: 'transform 240ms cubic-bezier(0.22, 1, 0.36, 1)' }}>
          <rect x="324" y="48" width="200" height="264" rx="4" fill="#11161F" stroke="#334155" strokeWidth="1.5" />
          <rect x="340" y="64" width="168" height="232" rx="3" fill="#171E2B" stroke="#263244" strokeWidth="1" />
          <line x1="328" y1="54" x2="328" y2="306" stroke="#10B981" strokeWidth="2" />
          <circle cx="346" cy="180" r="5" fill="#0A0D12" stroke="#10B981" strokeWidth="1.5" />
        </g>

        {/* Architectural coordinates footer */}
        <text x="68" y="310" fill="#7B8EA3" fontFamily="monospace" fontSize="11">
          AURORA VAULT CHAMBER // LOCAL SQLITE + CLAIM SENTINEL
        </text>
      </svg>
    </div>
  );
}
