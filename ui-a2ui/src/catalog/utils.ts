export interface WmoDescription {
  icon: string;
  label: string;
}

export function wmoInfo(code: number | undefined): WmoDescription {
  const c = typeof code === 'number' && Number.isFinite(code) ? code : 0;
  if (c === 0) return { icon: '☀️', label: 'Bezchmurnie' };
  if (c === 1) return { icon: '🌤️', label: 'Przeważnie pogodnie' };
  if (c === 2) return { icon: '⛅', label: 'Częściowe zachmurzenie' };
  if (c === 3) return { icon: '☁️', label: 'Pochmurno' };
  if (c === 45 || c === 48) return { icon: '🌫️', label: 'Mgła' };
  if (c >= 51 && c <= 57) return { icon: '🌦️', label: 'Mżawka' };
  if ((c >= 61 && c <= 67) || (c >= 80 && c <= 82)) return { icon: '🌧️', label: 'Deszcz' };
  if ((c >= 71 && c <= 77) || c === 85 || c === 86) return { icon: '❄️', label: 'Śnieg' };
  if (c >= 95) return { icon: '⛈️', label: 'Burza' };
  return { icon: '🌡️', label: `WMO ${c}` };
}

export function formatTemp(tempC: number | undefined, unit: 'C' | 'F' = 'C', digits = 1): string {
  if (typeof tempC !== 'number' || !Number.isFinite(tempC)) return '—';
  const val = unit === 'F' ? (tempC * 9) / 5 + 32 : tempC;
  return `${val.toFixed(digits)}°${unit}`;
}

export function convertTemp(tempC: number, unit: 'C' | 'F' = 'C'): number {
  return unit === 'F' ? (tempC * 9) / 5 + 32 : tempC;
}

export interface AqiTone {
  badgeClass: 'good' | 'fair' | 'moderate' | 'poor';
  colorVar: string;
  defaultLabel: string;
}

export function aqiTone(aqi: number | undefined): AqiTone {
  const v = typeof aqi === 'number' && Number.isFinite(aqi) ? aqi : 0;
  if (v <= 20) return { badgeClass: 'good', colorVar: 'var(--good)', defaultLabel: 'Dobra' };
  if (v <= 40) return { badgeClass: 'fair', colorVar: 'var(--fair)', defaultLabel: 'Umiarkowana' };
  if (v <= 60) return { badgeClass: 'moderate', colorVar: 'var(--moderate)', defaultLabel: 'Dostateczna' };
  return { badgeClass: 'poor', colorVar: 'var(--poor)', defaultLabel: 'Zła' };
}

export function formatHourLabel(isoTime: string): string {
  const idx = isoTime.indexOf('T');
  return idx >= 0 ? isoTime.slice(idx + 1, idx + 6) : isoTime;
}
