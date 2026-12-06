import { createComponentImplementation } from '@a2ui/react';
import { SnowConditionsCardApi } from '../schemas';
import { strings } from '../i18n';

const TONE_CLASS: Record<string, 'good' | 'fair' | 'poor'> = {
  good: 'good',
  fair: 'fair',
  poor: 'poor',
};

export const SnowConditionsCardImpl = createComponentImplementation(
  SnowConditionsCardApi,
  ({ props }) => {
    if (typeof props.snowDepthCm !== 'number' || !Number.isFinite(props.snowDepthCm)) {
      return null;
    }

    const t = strings(props.language);
    const depthCm = Math.max(0, props.snowDepthCm);
    const fresh24h = typeof props.snowfall24hCm === 'number' ? Math.max(0, props.snowfall24hCm) : 0;
    const sum7d = typeof props.snowfall7dCm === 'number' ? Math.max(0, props.snowfall7dCm) : 0;
    const gusts = typeof props.windGustsKmh === 'number' ? props.windGustsKmh : undefined;
    const freezingM = typeof props.freezingLevelM === 'number' ? Math.round(props.freezingLevelM) : undefined;
    const elevationM = typeof props.elevationM === 'number' ? Math.round(props.elevationM) : undefined;
    const visibilityKm = typeof props.visibilityKm === 'number' ? props.visibilityKm : undefined;

    const slopeBadge = TONE_CLASS[props.slopeTone ?? 'good'] ?? 'good';
    const liftBadge = TONE_CLASS[props.liftTone ?? 'good'] ?? 'good';
    const maxScaleCm = 150;
    const progressVal = Math.min(maxScaleCm, Math.max(0, Math.round(depthCm)));

    const aboveFreezingLine =
      elevationM !== undefined && freezingM !== undefined ? elevationM >= freezingM : undefined;

    return (
      <article className="meteo-card snow-card">
        <header className="card-header">
          <div>
            <span className="section-label">{t.snowSectionLabel}</span>
            {props.locationName ? (
              <h3 className="card-title">
                ❄️ {props.locationName}
                {elevationM !== undefined ? ` · ${elevationM} ${t.snowElevationUnit}` : ''}
              </h3>
            ) : null}
          </div>
          <div className="topbar-controls">
            {fresh24h >= 5 ? (
              <span className="badge good">Powder +{fresh24h.toFixed(1)} cm</span>
            ) : null}
            <span className={`badge ${slopeBadge}`}>
              {props.slopeRating || (depthCm >= 20 ? t.snowGoodConditions : t.snowWinterConditions)}
            </span>
          </div>
        </header>

        <div className="snow-hero">
          <div className="snow-depth-readout">
            <span className="snow-depth-number">{Math.round(depthCm)}</span>
            <span className="snow-depth-unit">{t.snowCoverUnit}</span>
          </div>
          <div className="snow-progress-col">
            <div className="snow-progress-labels">
              <span>{t.snowBaseLabel}</span>
              <span>
                {t.snowFresh24h}: <strong>+{fresh24h.toFixed(1)} cm</strong> · {t.snowSum7d}:{' '}
                <strong>+{sum7d.toFixed(1)} cm</strong>
              </span>
            </div>
            <progress
              className="snow-progress"
              value={progressVal}
              max={maxScaleCm}
              aria-label={t.snowProgressAria(Math.round(depthCm))}
            />
          </div>
        </div>

        <div className="metrics-grid">
          <div className="metric-item">
            <span className="metric-label">{t.freezingLevel}</span>
            <span className="metric-value">
              {freezingM !== undefined ? `${freezingM} ${t.snowElevationUnit}` : '—'}
            </span>
            {aboveFreezingLine !== undefined ? (
              <span className="card-subtitle">
                {aboveFreezingLine ? t.aboveFreezing : t.belowFreezing}
              </span>
            ) : null}
          </div>

          <div className="metric-item">
            <span className="metric-label">{t.windGusts}</span>
            <span className="metric-value">
              {gusts !== undefined ? `${gusts.toFixed(0)} km/h` : '—'}
            </span>
            {props.liftStatus ? (
              <span className={`badge ${liftBadge}`} style={{ alignSelf: 'flex-start', marginTop: 2 }}>
                {props.liftStatus}
              </span>
            ) : null}
          </div>

          <div className="metric-item">
            <span className="metric-label">{t.visibility}</span>
            <span className="metric-value">
              {visibilityKm !== undefined ? `${visibilityKm.toFixed(1)} km` : '—'}
            </span>
            {visibilityKm !== undefined ? (
              <span className="card-subtitle">
                {visibilityKm >= 8 ? t.visGood : visibilityKm >= 2 ? t.visModerate : t.visFog}
              </span>
            ) : null}
          </div>

          <div className="metric-item">
            <span className="metric-label">{t.freshSnow24h}</span>
            <span className="metric-value">+{fresh24h.toFixed(1)} cm</span>
            <span className="card-subtitle">
              {t.forecast7d}: +{sum7d.toFixed(1)} cm
            </span>
          </div>
        </div>
      </article>
    );
  },
);
