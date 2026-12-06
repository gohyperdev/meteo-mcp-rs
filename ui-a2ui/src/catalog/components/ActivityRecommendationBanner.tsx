import { createComponentImplementation } from '@a2ui/react';
import { ActivityRecommendationBannerApi } from '../schemas';

const VERDICT_META: Record<string, { badgeClass: 'good' | 'fair' | 'poor'; label: string }> = {
  recommended: { badgeClass: 'good', label: 'Polecane' },
  caution: { badgeClass: 'fair', label: 'Z ostrożnością' },
  avoid: { badgeClass: 'poor', label: 'Odradzane' },
};

export const ActivityRecommendationBannerImpl = createComponentImplementation(
  ActivityRecommendationBannerApi,
  ({ props }) => {
    const verdict = VERDICT_META[props.verdict] ?? VERDICT_META.caution;
    const primaryAction =
      typeof props.primaryAction === 'function' ? props.primaryAction : undefined;
    const secondaryAction =
      typeof props.secondaryAction === 'function' ? props.secondaryAction : undefined;

    return (
      <article className={`meteo-card activity-banner verdict-${props.verdict}`}>
        <header className="card-header">
          <div>
            <span className="section-label">{props.activity}</span>
            <h2 className="card-title">{props.headline}</h2>
          </div>
          <span className={`badge ${verdict.badgeClass}`}>{verdict.label}</span>
        </header>

        <p>{props.summary}</p>

        {(primaryAction || secondaryAction) ? (
          <footer className="banner-actions">
            {primaryAction ? (
              <button
                type="button"
                className="ui-btn primary"
                onClick={() => {
                  void primaryAction();
                }}
              >
                {props.primaryActionLabel || 'Odśwież dane'}
              </button>
            ) : null}
            {secondaryAction ? (
              <button
                type="button"
                className="ui-btn"
                onClick={() => {
                  void secondaryAction();
                }}
              >
                {props.secondaryActionLabel ||
                  `Przełącz na °${props.unit === 'F' ? 'C' : 'F'}`}
              </button>
            ) : null}
          </footer>
        ) : null}
      </article>
    );
  },
);
