import { z } from 'zod';
import {
  ActionSchema,
  DynamicBooleanSchema,
  DynamicNumberSchema,
  DynamicStringSchema,
  DynamicValueSchema,
} from '@a2ui/web_core/v1_0';

export const WEATHER_CATALOG_ID = 'https://meteo-a2ui.dev/catalogs/weather/v1_0/catalog.json';

export const CurrentWeatherCardApi = {
  name: 'CurrentWeatherCard',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    city: DynamicStringSchema,
    country: DynamicStringSchema.optional(),
    coordinatesLabel: DynamicStringSchema.optional(),
    unit: DynamicStringSchema.optional(),
    temperatureC: DynamicNumberSchema,
    apparentTemperatureC: DynamicNumberSchema,
    windSpeedKmh: DynamicNumberSchema,
    humidityPct: DynamicNumberSchema.optional(),
    pressureHpa: DynamicNumberSchema.optional(),
    precipitationMm: DynamicNumberSchema.optional(),
    weatherCode: DynamicNumberSchema,
    onRefresh: ActionSchema.optional(),
    onToggleUnit: ActionSchema.optional(),
  }),
};

export const AirQualityGaugeApi = {
  name: 'AirQualityGauge',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    locationName: DynamicStringSchema.optional(),
    europeanAqi: DynamicNumberSchema,
    pm25: DynamicNumberSchema.optional(),
    pm10: DynamicNumberSchema.optional(),
    activityContext: DynamicStringSchema.optional(),
    outdoorRating: DynamicStringSchema,
    adviceText: DynamicStringSchema.optional(),
  }),
};

export const HourlyForecastChartApi = {
  name: 'HourlyForecastChart',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    title: DynamicStringSchema.optional(),
    hoursLimit: DynamicNumberSchema,
    unit: DynamicStringSchema.optional(),
    series: DynamicValueSchema,
    allowRangeSwitch: DynamicBooleanSchema.optional(),
    onRangeChange: ActionSchema.optional(),
  }),
};

export const MultiCityComparisonTableApi = {
  name: 'MultiCityComparisonTable',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    title: DynamicStringSchema.optional(),
    timeframeLabel: DynamicStringSchema.optional(),
    unit: DynamicStringSchema.optional(),
    rows: DynamicValueSchema,
    selectedCityId: DynamicStringSchema.optional(),
    onSelectCity: ActionSchema.optional(),
  }),
};

export const ActivityRecommendationBannerApi = {
  name: 'ActivityRecommendationBanner',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    activity: DynamicStringSchema,
    verdict: DynamicStringSchema,
    headline: DynamicStringSchema,
    summary: DynamicStringSchema,
    unit: DynamicStringSchema.optional(),
    primaryActionLabel: DynamicStringSchema.optional(),
    primaryAction: ActionSchema.optional(),
    secondaryActionLabel: DynamicStringSchema.optional(),
    secondaryAction: ActionSchema.optional(),
  }),
};

export const SnowConditionsCardApi = {
  name: 'SnowConditionsCard',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    locationName: DynamicStringSchema.optional(),
    snowDepthCm: DynamicNumberSchema.optional(),
    snowfall24hCm: DynamicNumberSchema.optional(),
    snowfall7dCm: DynamicNumberSchema.optional(),
    freezingLevelM: DynamicNumberSchema.optional(),
    elevationM: DynamicNumberSchema.optional(),
    windGustsKmh: DynamicNumberSchema.optional(),
    visibilityKm: DynamicNumberSchema.optional(),
    slopeRating: DynamicStringSchema.optional(),
    slopeTone: DynamicStringSchema.optional(),
    liftStatus: DynamicStringSchema.optional(),
    liftTone: DynamicStringSchema.optional(),
  }),
};

export const SkiResortVideoCardApi = {
  name: 'SkiResortVideoCard',
  schema: z.object({
    /** UI language (`pl` default, or `en`), typically bound to `/prefs/language`. */
    language: DynamicStringSchema.optional(),
    videoId: DynamicStringSchema.optional(),
    resortName: DynamicStringSchema.optional(),
    title: DynamicStringSchema.optional(),
    badgeLabel: DynamicStringSchema.optional(),
  }),
};
