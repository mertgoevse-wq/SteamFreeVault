interface LoadingSkeletonProps {
  /** Localised announcement for the single polite status message. */
  label: string;
}

/** Decorative placeholder line. Sizes are chosen by the modifier class only. */
function Line({ size }: { size?: 'short' | 'title' | 'value' }) {
  const modifier = size ? ` skeleton-line-${size}` : '';
  return <span className={`skeleton-line skeleton-block${modifier}`} aria-hidden="true" />;
}

/**
 * Placeholder geometry for the first paint. The shapes mirror the overview
 * masthead, capability tiers, KPI row, and the two-column panel stack so the
 * layout does not jump when real data arrives. Only one element is exposed to
 * assistive technology, the polite status message, and the shell is marked
 * busy so a screen reader can announce that the region is still filling in.
 */
export function LoadingSkeleton({ label }: LoadingSkeletonProps) {
  return (
    <div className="skeleton-shell" aria-busy="true">
      <p className="sr-only" role="status" aria-live="polite">
        {label}
      </p>

      <div className="skeleton-masthead" aria-hidden="true">
        <div className="skeleton-masthead-copy">
          <Line />
          <Line size="short" />
        </div>
        <div className="skeleton-actions">
          <span className="skeleton-pill skeleton-block" aria-hidden="true" />
          <span className="skeleton-pill skeleton-block" aria-hidden="true" />
        </div>
      </div>

      <div className="skeleton-card" aria-hidden="true">
        <Line size="title" />
        <div className="tier-grid">
          {[0, 1, 2, 3].map((slot) => (
            <div key={slot} className="skeleton-tier">
              <Line size="short" />
              <Line />
            </div>
          ))}
        </div>
      </div>

      <div className="kpi-grid" aria-hidden="true">
        {[0, 1, 2, 3].map((slot) => (
          <div key={slot} className="skeleton-card skeleton-card-compact">
            <Line size="short" />
            <Line size="value" />
          </div>
        ))}
      </div>

      <div className="two-col-grid" aria-hidden="true">
        {[0, 1].map((slot) => (
          <div key={slot} className="skeleton-card">
            <Line size="title" />
            <Line />
            <Line />
            <Line size="short" />
          </div>
        ))}
      </div>
    </div>
  );
}
