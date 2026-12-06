import { createComponentImplementation } from '@a2ui/react';
import { CurrentWeatherCardApi } from '../schemas';
import { formatTemp, wmoInfo } from '../utils';

export const CurrentWeatherCardImpl = createComponentImplementation(
  CurrentWeatherCardApi,
  ({ props }) => {
    const unit = props.unit === 'F' ? 'F' : 'C';
    const wmo = wmoInfo(props.weatherCode);
    const onRefresh = typeof props.onRefresh === 'function' ? props.onRefresh : undefined;
    const onToggleUnit = typeof props.onToggleUnit === 'function' ? props.onToggleUnit : undefined;

    return (
      <article className="meteo-card">
        <header className="card-header">
          <div>
            <h2 className="card-title">
              {props.city}
              {props.country ? `, ${props.country}` : ''}
            </h2>
            {props.coordinatesLabel ? (
              <p className="card-subtitle">{props.coordinatesLabel}</p>
            ) : null}
          </div>
          <div className="topbar-controls">
            {onToggleUnit ? (
              <button
                type="button"
                className="ui-btn"
                onClick={() => {
                  void onToggleUnit();
                }}
              >
                °{unit === 'C' ? 'F' : 'C'}
              </button>
            ) : null}
            {onRefresh ? (
              <button
                type="button"
                className="ui-btn"
                onClick={() => {
                  void onRefresh();
                }}
              >
                Odśwież
              </button>
            ) : null}
          </div>
        </header>

        <div className="current-hero">
          <span className="weather-emoji" aria-hidden="true">
            {wmo.icon}
          </span>
          <div>
            <div className="temp-display">{formatTemp(props.temperatureC, unit)}</div>
            <div className="card-subtitle">
              {wmo.label} · Odczuwalna {formatTemp(props.apparentTemperatureC, unit)}
            </div>
          </div>
        </div>

        <div className="metrics-grid">
          <div className="metric-item">
            <span className="metric-label">Wiatr</span>
            <span className="metric-value">{props.windSpeedKmh.toFixed(1)} km/h</span>
          </div>
          <div className="metric-item">
            <span className="metric-label">Wilgotność</span>
            <span className="metric-value">
              {typeof props.humidityPct === 'number' ? `${Math.round(props.humidityPct)}%` : '—'}
            </span>
          </div>
          <div className="metric-item">
            <span className="metric-label">Ciśnienie</span>
            <span className="metric-value">
              {typeof props.pressureHpa === 'number' ? `${Math.round(props.pressureHpa)} hPa` : '—'}
            </span>
          </div>
          <div className="metric-item">
            <span className="metric-label">Opady</span>
            <span className="metric-value">
              {typeof props.precipitationMm === 'number'
                ? `${props.precipitationMm.toFixed(1)} mm`
                : '—'}
            </span>
          </div>
        </div>
      </article>
    );
  },
);
