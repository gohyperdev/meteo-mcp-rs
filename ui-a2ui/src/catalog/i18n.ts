export type Locale = 'pl' | 'en';

/** Normalizes any incoming `language` prop (e.g. `en`, `en-US`) to a supported locale; defaults to Polish. */
export function resolveLocale(value: unknown): Locale {
  if (typeof value === 'string' && value.trim().toLowerCase().startsWith('en')) {
    return 'en';
  }
  return 'pl';
}

const STRINGS = {
  pl: {
    wmo: {
      clear: 'Bezchmurnie',
      mainlyClear: 'Przeważnie pogodnie',
      partlyCloudy: 'Częściowe zachmurzenie',
      overcast: 'Pochmurno',
      fog: 'Mgła',
      drizzle: 'Mżawka',
      rain: 'Deszcz',
      snow: 'Śnieg',
      thunderstorm: 'Burza',
    },
    aqi: { good: 'Dobra', fair: 'Umiarkowana', moderate: 'Dostateczna', poor: 'Zła' },
    verdict: { recommended: 'Polecane', caution: 'Z ostrożnością', avoid: 'Odradzane' },
    activity: {
      running: 'Bieganie',
      cycling: 'Rower',
      walking: 'Spacer',
      general: 'Aktywność na zewnątrz',
    } as Record<string, string>,
    refresh: 'Odśwież',
    refreshData: 'Odśwież dane',
    switchTo: (unit: string) => `Przełącz na °${unit}`,
    feelsLike: 'Odczuwalna',
    wind: 'Wiatr',
    humidity: 'Wilgotność',
    pressure: 'Ciśnienie',
    precipitation: 'Opady',
    airQualityLabel: 'Jakość powietrza (EU AQI)',
    rating: 'ocena',
    context: 'Kontekst',
    hourlyForecast: 'Prognoza godzinowa',
    nextHours: (h: number) => `Najbliższe ${h}h`,
    precipLegend: 'Opady (%)',
    hourRange: 'Zakres godzin',
    noHourlyData: 'Brak danych godzinowych do wyświetlenia.',
    chartAria: (h: number) => `Wykres temperatury i opadów na ${h} godzin`,
    cityComparison: 'Porównanie miast',
    comparisonFallbackTitle: 'Zestawienie warunków pogodowych',
    clickCityHint: 'Kliknij miasto, aby odświeżyć jego szczegóły',
    colCity: 'Miasto',
    colConditions: 'Warunki',
    colTemp: 'Temp (min / max)',
    colPrecip: 'Opady',
    colWind: 'Wiatr',
    toolCallError: 'Błąd wywołania narzędzia MCP',
    toolReturnedError: 'Narzędzie MCP zwróciło błąd.',
    syncing: 'Synchronizacja MCP…',
    previewMode: 'Tryb podglądu',
    collapse: 'Widok zwinięty',
    fullscreen: 'Pełny ekran',
    waiting: 'Oczekiwanie na kompozycję interfejsu A2UI 1.0 z serwera MCP…',
  },
  en: {
    wmo: {
      clear: 'Clear sky',
      mainlyClear: 'Mainly clear',
      partlyCloudy: 'Partly cloudy',
      overcast: 'Overcast',
      fog: 'Fog',
      drizzle: 'Drizzle',
      rain: 'Rain',
      snow: 'Snow',
      thunderstorm: 'Thunderstorm',
    },
    aqi: { good: 'Good', fair: 'Fair', moderate: 'Moderate', poor: 'Poor' },
    verdict: { recommended: 'Recommended', caution: 'Use caution', avoid: 'Not advised' },
    activity: {
      running: 'Running',
      cycling: 'Cycling',
      walking: 'Walking',
      general: 'Outdoor activity',
    } as Record<string, string>,
    refresh: 'Refresh',
    refreshData: 'Refresh data',
    switchTo: (unit: string) => `Switch to °${unit}`,
    feelsLike: 'Feels like',
    wind: 'Wind',
    humidity: 'Humidity',
    pressure: 'Pressure',
    precipitation: 'Precipitation',
    airQualityLabel: 'Air quality (EU AQI)',
    rating: 'rating',
    context: 'Context',
    hourlyForecast: 'Hourly forecast',
    nextHours: (h: number) => `Next ${h}h`,
    precipLegend: 'Precip. (%)',
    hourRange: 'Hour range',
    noHourlyData: 'No hourly data to display.',
    chartAria: (h: number) => `Temperature and precipitation chart for ${h} hours`,
    cityComparison: 'City comparison',
    comparisonFallbackTitle: 'Weather conditions overview',
    clickCityHint: 'Click a city to refresh its details',
    colCity: 'City',
    colConditions: 'Conditions',
    colTemp: 'Temp (min / max)',
    colPrecip: 'Precip.',
    colWind: 'Wind',
    toolCallError: 'MCP tool call failed',
    toolReturnedError: 'The MCP tool returned an error.',
    syncing: 'Syncing MCP…',
    previewMode: 'Preview mode',
    collapse: 'Collapse',
    fullscreen: 'Fullscreen',
    waiting: 'Waiting for the MCP server to compose the A2UI 1.0 interface…',
  },
} as const;

export type Strings = (typeof STRINGS)[Locale];

export function strings(locale: unknown): Strings {
  return STRINGS[resolveLocale(locale)];
}
