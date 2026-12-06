import { createComponentImplementation } from '@a2ui/react';
import { ActivityRecommendationBannerApi } from '../schemas';
import { strings } from '../i18n';

type VerdictKey = 'recommended' | 'caution' | 'avoid';

const VERDICT_BADGE: Record<VerdictKey, 'good' | 'fair' | 'poor'> = {
  recommended: 'good',
  caution: 'fair',
  avoid: 'poor',
};

export const ActivityRecommendationBannerImpl = createComponentImplementation(
  ActivityRecommendationBannerApi,
  ({ props }) => {
    const t = strings(props.language);
    const verdictKey: VerdictKey =
      props.verdict in VERDICT_BADGE ? (props.verdict as VerdictKey) : 'caution';
    const verdict = { badgeClass: VERDICT_BADGE[verdictKey], label: t.verdict[verdictKey] };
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
                {props.primaryActionLabel || t.refreshData}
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
                {props.secondaryActionLabel || t.switchTo(props.unit === 'F' ? 'C' : 'F')}
              </button>
            ) : null}
          </footer>
        ) : null}
      </article>
    );
  },
);
