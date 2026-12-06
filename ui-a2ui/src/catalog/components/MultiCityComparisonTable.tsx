import { createComponentImplementation } from '@a2ui/react';
import { MultiCityComparisonTableApi } from '../schemas';
import { aqiTone, formatTemp, wmoInfo } from '../utils';
import { strings } from '../i18n';

export interface CityComparisonRow {
  id: string;
  city: string;
  country?: string;
  latitude: number;
  longitude: number;
  weatherCode: number;
  tempMinC: number;
  tempMaxC: number;
  precipitationSumMm: number;
  snowDepthCm?: number;
  snowfallSumCm?: number;
  windMaxKmh: number;
  europeanAqi?: number | null;
}

export const MultiCityComparisonTableImpl = createComponentImplementation(
  MultiCityComparisonTableApi,
  ({ props, context }) => {
    const unit = props.unit === 'F' ? 'F' : 'C';
    const t = strings(props.language);
    const rows = (Array.isArray(props.rows) ? props.rows : []) as CityComparisonRow[];
    const showSnowColumn = rows.some(
      (r) =>
        (typeof r.snowDepthCm === 'number' && r.snowDepthCm > 0) ||
        (typeof r.snowfallSumCm === 'number' && r.snowfallSumCm > 0),
    );
    const onSelectCity = typeof props.onSelectCity === 'function' ? props.onSelectCity : undefined;

    const handleRowClick = (row: CityComparisonRow) => {
      context.dataContext.set('/prefs/selectedCity', row.city);
      context.dataContext.set('/prefs/selectedCityLat', row.latitude);
      context.dataContext.set('/prefs/selectedCityLon', row.longitude);
      if (onSelectCity) {
        void onSelectCity();
      }
    };

    return (
      <article className="meteo-card">
        <header className="card-header">
          <div>
            <span className="section-label">{t.cityComparison}</span>
            <h3 className="card-title">{props.title || t.comparisonFallbackTitle}</h3>
            {props.timeframeLabel ? (
              <p className="card-subtitle">{props.timeframeLabel}</p>
            ) : null}
          </div>
          {onSelectCity ? (
            <span className="card-subtitle">{t.clickCityHint}</span>
          ) : null}
        </header>

        <div className="table-wrap">
          <table className="comparison-table">
            <thead>
              <tr>
                <th>{t.colCity}</th>
                <th>{t.colConditions}</th>
                <th>{t.colTemp}</th>
                {showSnowColumn ? <th>{t.colSnow}</th> : null}
                <th>{t.colPrecip}</th>
                <th>{t.colWind}</th>
                <th>EU AQI</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => {
                const wmo = wmoInfo(row.weatherCode, props.language);
                const isSelected = props.selectedCityId === row.id || props.selectedCityId === row.city;
                const hasAqi = typeof row.europeanAqi === 'number';
                const tone = aqiTone(hasAqi ? row.europeanAqi ?? 0 : 0, props.language);
                return (
                  <tr
                    key={row.id || row.city}
                    className={isSelected ? 'selected' : undefined}
                    onClick={() => handleRowClick(row)}
                    tabIndex={0}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter' || e.key === ' ') {
                        e.preventDefault();
                        handleRowClick(row);
                      }
                    }}
                  >
                    <td>
                      <strong>{row.city}</strong>
                      {row.country ? (
                        <div className="card-subtitle">{row.country}</div>
                      ) : null}
                    </td>
                    <td>
                      <span aria-hidden="true">{wmo.icon}</span> {wmo.label}
                    </td>
                    <td>
                      {formatTemp(row.tempMinC, unit)} /{' '}
                      <strong>{formatTemp(row.tempMaxC, unit)}</strong>
                    </td>
                    {showSnowColumn ? (
                      <td>
                        <strong>{Math.round(row.snowDepthCm ?? 0)} cm</strong>
                        {(row.snowfallSumCm ?? 0) > 0 ? (
                          <span className="card-subtitle">
                            {' '}
                            (+{(row.snowfallSumCm ?? 0).toFixed(1)} cm)
                          </span>
                        ) : null}
                      </td>
                    ) : null}
                    <td>{row.precipitationSumMm.toFixed(1)} mm</td>
                    <td>{row.windMaxKmh.toFixed(1)} km/h</td>
                    <td>
                      {hasAqi ? (
                        <span className={`badge ${tone.badgeClass}`}>
                          {Math.round(row.europeanAqi!)} · {tone.defaultLabel}
                        </span>
                      ) : (
                        '—'
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </article>
    );
  },
);
