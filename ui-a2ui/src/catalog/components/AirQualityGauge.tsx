import type { CSSProperties } from 'react';
import { createComponentImplementation } from '@a2ui/react';
import { AirQualityGaugeApi } from '../schemas';
import { aqiTone } from '../utils';
import { strings } from '../i18n';

export const AirQualityGaugeImpl = createComponentImplementation(
  AirQualityGaugeApi,
  ({ props }) => {
    const aqi = Math.max(0, Math.round(props.europeanAqi));
    const pct = Math.min(100, Math.max(4, Math.round((aqi / 100) * 100)));
    const t = strings(props.language);
    const tone = aqiTone(aqi, props.language);
    const contextLabel = props.activityContext
      ? t.activity[props.activityContext] ?? props.activityContext
      : undefined;

    const ringStyle = {
      '--value': pct,
      '--fill-color': tone.colorVar,
    } as CSSProperties;

    return (
      <article className="meteo-card">
        <header className="card-header">
          <div>
            <span className="section-label">{t.airQualityLabel}</span>
            {props.locationName ? (
              <h3 className="card-title">{props.locationName}</h3>
            ) : null}
          </div>
          <span className={`badge ${tone.badgeClass}`}>
            {props.outdoorRating || tone.defaultLabel}
          </span>
        </header>

        <div className="aqi-layout">
          <div className="progress-ring-wrapper">
            <progress
              className="aqi-ring"
              value={pct}
              max={100}
              style={ringStyle}
              aria-label={`EU AQI ${aqi}`}
              aria-valuetext={`EU AQI ${aqi}, ${t.rating}: ${props.outdoorRating || tone.defaultLabel}`}
            />
            <div className="progress-ring-content" aria-hidden="true">
              <span className="aqi-number">{aqi}</span>
              <span className="aqi-unit">EU AQI</span>
            </div>
          </div>

          <div className="aqi-meta">
            {contextLabel ? (
              <div className="metric-label">
                {t.context}: {contextLabel}
              </div>
            ) : null}
            {props.adviceText ? <p>{props.adviceText}</p> : null}
            <div className="pm-row">
              <div className="metric-item">
                <span className="metric-label">PM2.5</span>
                <span className="metric-value">
                  {typeof props.pm25 === 'number' ? `${props.pm25.toFixed(1)} µg/m³` : '—'}
                </span>
              </div>
              <div className="metric-item">
                <span className="metric-label">PM10</span>
                <span className="metric-value">
                  {typeof props.pm10 === 'number' ? `${props.pm10.toFixed(1)} µg/m³` : '—'}
                </span>
              </div>
            </div>
          </div>
        </div>
      </article>
    );
  },
);
