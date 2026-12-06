import { createComponentImplementation } from '@a2ui/react';
import { HourlyForecastChartApi } from '../schemas';
import { convertTemp, formatHourLabel, wmoInfo } from '../utils';
import { strings } from '../i18n';

interface HourlySeries {
  time?: string[];
  temperature_2m?: number[];
  precipitation_probability?: number[];
  weather_code?: number[];
}

const HOUR_PRESETS = [3, 12, 24] as const;

export const HourlyForecastChartImpl = createComponentImplementation(
  HourlyForecastChartApi,
  ({ props, context }) => {
    const unit = props.unit === 'F' ? 'F' : 'C';
    const t = strings(props.language);
    const rawSeries = (props.series ?? {}) as HourlySeries;
    const times = Array.isArray(rawSeries.time) ? rawSeries.time : [];
    const tempsC = Array.isArray(rawSeries.temperature_2m) ? rawSeries.temperature_2m : [];
    const precips = Array.isArray(rawSeries.precipitation_probability)
      ? rawSeries.precipitation_probability
      : [];
    const codes = Array.isArray(rawSeries.weather_code) ? rawSeries.weather_code : [];

    const limit = Math.max(1, Math.min(times.length || 1, Math.round(props.hoursLimit || 24)));
    const sliceTimes = times.slice(0, limit);
    const sliceTemps = tempsC.slice(0, limit).map((t) => convertTemp(Number(t ?? 0), unit));
    const slicePrecips = precips.slice(0, limit).map((p) => Number(p ?? 0));
    const sliceCodes = codes.slice(0, limit);

    const onRangeChange =
      typeof props.onRangeChange === 'function' ? props.onRangeChange : undefined;

    const handleSelectHours = (hours: number) => {
      context.dataContext.set('/prefs/hoursLimit', hours);
      if (onRangeChange) {
        void onRangeChange();
      }
    };

    const width = Math.max(360, sliceTimes.length * 46);
    const height = 185;
    const padL = 32;
    const padR = 18;
    const padT = 26;
    const padB = 42;
    const chartW = width - padL - padR;
    const chartH = height - padT - padB;

    const minT = sliceTemps.length ? Math.min(...sliceTemps) : 0;
    const maxT = sliceTemps.length ? Math.max(...sliceTemps) : 10;
    const spanT = Math.max(2, maxT - minT);

    const xAt = (idx: number) =>
      sliceTimes.length <= 1
        ? padL + chartW / 2
        : padL + (idx / (sliceTimes.length - 1)) * chartW;
    const yTemp = (t: number) => padT + chartH - ((t - minT) / spanT) * chartH;

    const polylinePoints = sliceTemps.map((t, i) => `${xAt(i).toFixed(1)},${yTemp(t).toFixed(1)}`).join(' ');

    return (
      <article className="meteo-card">
        <header className="card-header">
          <div>
            <span className="section-label">{t.hourlyForecast}</span>
            <h3 className="card-title">{props.title || t.nextHours(limit)}</h3>
          </div>
          <div className="topbar-controls">
            <span className="chart-legend">
              <span>
                <span className="legend-dot" style={{ background: 'var(--temp-warm)' }} />
                Temp (°{unit})
              </span>
              <span>
                <span className="legend-dot" style={{ background: 'var(--precip-blue)' }} />
                {t.precipLegend}
              </span>
            </span>
            {props.allowRangeSwitch !== false ? (
              <div className="topbar-controls" role="group" aria-label={t.hourRange}>
                {HOUR_PRESETS.map((h) => (
                  <button
                    key={h}
                    type="button"
                    className={`ui-btn ${limit === h ? 'active' : ''}`}
                    onClick={() => handleSelectHours(h)}
                  >
                    {h}h
                  </button>
                ))}
              </div>
            ) : null}
          </div>
        </header>

        {sliceTimes.length === 0 ? (
          <p className="card-subtitle">{t.noHourlyData}</p>
        ) : (
          <div className="chart-scroll">
            <svg
              viewBox={`0 0 ${width} ${height}`}
              width={width}
              height={height}
              role="img"
              aria-label={t.chartAria(limit)}
              style={{ display: 'block', minWidth: '100%' }}
            >
              {/* Precipitation probability bars */}
              {slicePrecips.map((p, i) => {
                const barH = Math.max(0, Math.min(100, p)) * 0.45;
                const x = xAt(i) - 8;
                const y = padT + chartH - barH;
                return (
                  <rect
                    key={`p-${i}`}
                    x={x}
                    y={y}
                    width={16}
                    height={barH}
                    rx={4}
                    fill="var(--precip-blue)"
                    opacity={0.35}
                  />
                );
              })}

              {/* Temperature line */}
              {sliceTemps.length > 1 ? (
                <polyline
                  fill="none"
                  stroke="var(--temp-warm)"
                  strokeWidth={2.5}
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  points={polylinePoints}
                />
              ) : null}

              {/* Data points and labels */}
              {sliceTimes.map((timeStr, i) => {
                const cx = xAt(i);
                const temp = sliceTemps[i] ?? 0;
                const cy = yTemp(temp);
                const wmo = wmoInfo(sliceCodes[i], props.language);
                return (
                  <g key={timeStr}>
                    <circle
                      cx={cx}
                      cy={cy}
                      r={4}
                      fill="var(--temp-warm)"
                      stroke="var(--bg-card)"
                      strokeWidth={1.5}
                    />
                    <text
                      x={cx}
                      y={cy - 9}
                      textAnchor="middle"
                      fontSize="11"
                      fontWeight="600"
                      fill="var(--text-primary)"
                    >
                      {Math.round(temp)}°
                    </text>
                    <text
                      x={cx}
                      y={height - 20}
                      textAnchor="middle"
                      fontSize="12"
                      aria-hidden="true"
                    >
                      {wmo.icon}
                    </text>
                    <text
                      x={cx}
                      y={height - 5}
                      textAnchor="middle"
                      fontSize="10.5"
                      fill="var(--text-muted)"
                    >
                      {formatHourLabel(timeStr)}
                    </text>
                  </g>
                );
              })}
            </svg>
          </div>
        )}
      </article>
    );
  },
);
