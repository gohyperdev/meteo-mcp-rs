import type { ProcessableMessage } from '@a2ui/web_core';
import { WEATHER_CATALOG_ID } from './catalog/schemas';

const BASIC_CATALOG_ID = 'https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json';

export type DemoScenarioKey = 'warsaw-running' | 'weekend-compare' | 'tokyo-standard';

export const DEMO_SCENARIOS: Record<DemoScenarioKey, { label: string; messages: ProcessableMessage[] }> = {
  'warsaw-running': {
    label: 'Bieganie · Warszawa',
    messages: [
      {
        version: '1.0',
        createSurface: {
          surfaceId: 'running-warsaw',
          catalogId: WEATHER_CATALOG_ID,
          components: [
            {
              id: 'root',
              component: 'Column',
              '@catalogId': BASIC_CATALOG_ID,
              children: ['run_banner', 'warsaw_aqi', 'warsaw_hourly'],
            },
            {
              id: 'run_banner',
              component: 'ActivityRecommendationBanner',
              activity: 'Bieganie · Warszawa',
              verdict: 'recommended',
              headline: { '@path': '/advice/headline' },
              summary: { '@path': '/advice/summary' },
              unit: { '@path': '/prefs/unit' },
              primaryActionLabel: 'Odśwież dane',
              primaryAction: {
                functionCall: {
                  '@call': 'refreshWeather',
                  args: {
                    name: { '@path': '/location/name' },
                    latitude: { '@path': '/location/latitude' },
                    longitude: { '@path': '/location/longitude' },
                  },
                },
              },
              secondaryActionLabel: 'Przełącz °C / °F',
              secondaryAction: {
                functionCall: {
                  '@call': 'switchUnit',
                  args: {
                    currentUnit: { '@path': '/prefs/unit' },
                  },
                },
              },
            },
            {
              id: 'warsaw_aqi',
              component: 'AirQualityGauge',
              locationName: { '@path': '/location/name' },
              europeanAqi: { '@path': '/airQuality/european_aqi' },
              pm25: { '@path': '/airQuality/pm2_5' },
              pm10: { '@path': '/airQuality/pm10' },
              activityContext: 'running',
              outdoorRating: { '@path': '/airQuality/rating' },
              adviceText: { '@path': '/airQuality/advice' },
            },
            {
              id: 'warsaw_hourly',
              component: 'HourlyForecastChart',
              title: 'Okno pogodowe na trening',
              hoursLimit: { '@path': '/prefs/hoursLimit' },
              unit: { '@path': '/prefs/unit' },
              series: { '@path': '/hourly' },
              allowRangeSwitch: true,
              onRangeChange: {
                functionCall: {
                  '@call': 'setForecastHours',
                  args: {
                    hoursLimit: { '@path': '/prefs/hoursLimit' },
                  },
                },
              },
            },
          ],
          dataModel: {
            prefs: { unit: 'C', hoursLimit: 3 },
            location: { name: 'Warszawa', latitude: 52.2297, longitude: 21.0122 },
            advice: {
              headline: 'Dobre warunki na trening biegowy',
              summary:
                'Czyste powietrze (EU AQI 22), ok. 9.4°C, słaby wiatr 11 km/h i niskie ryzyko opadów w najbliższych 3 godzinach.',
            },
            airQuality: {
              european_aqi: 22,
              pm2_5: 7.8,
              pm10: 13.4,
              rating: 'Dobra',
              advice: 'Bez ograniczeń dla intensywnego biegu na zewnątrz.',
            },
            hourly: {
              time: [
                '2026-12-06T13:00',
                '2026-12-06T14:00',
                '2026-12-06T15:00',
                '2026-12-06T16:00',
                '2026-12-06T17:00',
                '2026-12-06T18:00',
                '2026-12-06T19:00',
                '2026-12-06T20:00',
                '2026-12-06T21:00',
                '2026-12-06T22:00',
                '2026-12-06T23:00',
                '2026-12-07T00:00',
              ],
              temperature_2m: [9.4, 9.1, 8.3, 7.2, 6.4, 5.8, 5.2, 4.9, 4.5, 4.1, 3.8, 3.5],
              precipitation_probability: [5, 5, 10, 15, 20, 20, 15, 10, 10, 5, 5, 5],
              weather_code: [1, 2, 2, 3, 3, 3, 2, 2, 1, 1, 1, 0],
            },
          },
        },
      },
    ],
  },

  'weekend-compare': {
    label: 'Porównanie · 3 miasta',
    messages: [
      {
        version: '1.0',
        createSurface: {
          surfaceId: 'weekend-comparison',
          catalogId: WEATHER_CATALOG_ID,
          components: [
            {
              id: 'root',
              component: 'Column',
              '@catalogId': BASIC_CATALOG_ID,
              children: ['cities_table', 'focused_city_card'],
            },
            {
              id: 'cities_table',
              component: 'MultiCityComparisonTable',
              title: 'Porównanie weekendowe',
              timeframeLabel: 'Gdańsk · Kraków · Zakopane',
              unit: { '@path': '/prefs/unit' },
              rows: { '@path': '/comparisonRows' },
              selectedCityId: { '@path': '/prefs/selectedCity' },
              onSelectCity: {
                functionCall: {
                  '@call': 'focusCity',
                  args: {
                    city: { '@path': '/prefs/selectedCity' },
                    latitude: { '@path': '/prefs/selectedCityLat' },
                    longitude: { '@path': '/prefs/selectedCityLon' },
                  },
                },
              },
            },
            {
              id: 'focused_city_card',
              component: 'CurrentWeatherCard',
              city: { '@path': '/focused/city' },
              country: { '@path': '/focused/country' },
              coordinatesLabel: { '@path': '/focused/coordinatesLabel' },
              unit: { '@path': '/prefs/unit' },
              temperatureC: { '@path': '/focused/temperatureC' },
              apparentTemperatureC: { '@path': '/focused/apparentTemperatureC' },
              windSpeedKmh: { '@path': '/focused/windSpeedKmh' },
              humidityPct: { '@path': '/focused/humidityPct' },
              pressureHpa: { '@path': '/focused/pressureHpa' },
              precipitationMm: { '@path': '/focused/precipitationMm' },
              weatherCode: { '@path': '/focused/weatherCode' },
            },
          ],
          dataModel: {
            prefs: {
              unit: 'C',
              selectedCity: 'Gdańsk',
              selectedCityLat: 54.352,
              selectedCityLon: 18.6466,
            },
            comparisonRows: [
              {
                id: 'gdansk',
                city: 'Gdańsk',
                country: 'Polska',
                latitude: 54.352,
                longitude: 18.6466,
                weatherCode: 2,
                tempMinC: 4.2,
                tempMaxC: 9.8,
                precipitationSumMm: 1.4,
                windMaxKmh: 24.5,
                europeanAqi: 16,
              },
              {
                id: 'krakow',
                city: 'Kraków',
                country: 'Polska',
                latitude: 50.0647,
                longitude: 19.945,
                weatherCode: 1,
                tempMinC: 2.1,
                tempMaxC: 11.2,
                precipitationSumMm: 0.0,
                windMaxKmh: 9.4,
                europeanAqi: 42,
              },
              {
                id: 'zakopane',
                city: 'Zakopane',
                country: 'Polska',
                latitude: 49.2992,
                longitude: 19.9496,
                weatherCode: 73,
                tempMinC: -3.5,
                tempMaxC: 2.4,
                precipitationSumMm: 6.2,
                windMaxKmh: 16.0,
                europeanAqi: 19,
              },
            ],
            focused: {
              city: 'Gdańsk',
              country: 'Polska',
              coordinatesLabel: '54.352°, 18.647° · Europe/Warsaw',
              temperatureC: 8.6,
              apparentTemperatureC: 5.4,
              windSpeedKmh: 21.0,
              humidityPct: 76,
              pressureHpa: 1014,
              precipitationMm: 0.0,
              weatherCode: 2,
            },
          },
        },
      },
    ],
  },

  'tokyo-standard': {
    label: 'Pogoda · Tokio',
    messages: [
      {
        version: '1.0',
        createSurface: {
          surfaceId: 'weather-tokyo',
          catalogId: WEATHER_CATALOG_ID,
          components: [
            {
              id: 'root',
              component: 'Column',
              '@catalogId': BASIC_CATALOG_ID,
              children: ['tokyo_current', 'tokyo_hourly'],
            },
            {
              id: 'tokyo_current',
              component: 'CurrentWeatherCard',
              city: { '@path': '/location/name' },
              country: { '@path': '/location/country' },
              coordinatesLabel: { '@path': '/location/coordinatesLabel' },
              unit: { '@path': '/prefs/unit' },
              temperatureC: { '@path': '/current/temperature_2m' },
              apparentTemperatureC: { '@path': '/current/apparent_temperature' },
              windSpeedKmh: { '@path': '/current/wind_speed_10m' },
              humidityPct: { '@path': '/current/relative_humidity_2m' },
              pressureHpa: { '@path': '/current/surface_pressure' },
              precipitationMm: { '@path': '/current/precipitation' },
              weatherCode: { '@path': '/current/weather_code' },
            },
            {
              id: 'tokyo_hourly',
              component: 'HourlyForecastChart',
              title: 'Najbliższe 24 godziny',
              hoursLimit: { '@path': '/prefs/hoursLimit' },
              unit: { '@path': '/prefs/unit' },
              series: { '@path': '/hourly' },
              allowRangeSwitch: true,
            },
          ],
          dataModel: {
            prefs: { unit: 'C', hoursLimit: 6 },
            location: {
              name: 'Tokio',
              country: 'Japonia',
              coordinatesLabel: '35.676°, 139.650° · Asia/Tokyo',
            },
            current: {
              temperature_2m: 14.2,
              apparent_temperature: 13.5,
              wind_speed_10m: 8.7,
              relative_humidity_2m: 54,
              surface_pressure: 1021,
              precipitation: 0.0,
              weather_code: 0,
            },
            hourly: {
              time: [
                '2026-12-06T20:00',
                '2026-12-06T21:00',
                '2026-12-06T22:00',
                '2026-12-06T23:00',
                '2026-12-07T00:00',
                '2026-12-07T01:00',
              ],
              temperature_2m: [14.2, 13.4, 12.6, 11.9, 11.1, 10.5],
              precipitation_probability: [0, 0, 5, 5, 10, 10],
              weather_code: [0, 0, 1, 1, 1, 2],
            },
          },
        },
      },
    ],
  },
};
