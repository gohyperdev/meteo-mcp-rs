import { z } from 'zod';
import { AgentFunction, Catalog, type FunctionApi } from '@a2ui/web_core';
import { DynamicNumberSchema, DynamicStringSchema } from '@a2ui/web_core/v1_0';
import type { ReactCatalogComponent } from '@a2ui/react';
import { WEATHER_CATALOG_ID } from './schemas';
import { CurrentWeatherCardImpl } from './components/CurrentWeatherCard';
import { AirQualityGaugeImpl } from './components/AirQualityGauge';
import { HourlyForecastChartImpl } from './components/HourlyForecastChart';
import { MultiCityComparisonTableImpl } from './components/MultiCityComparisonTable';
import { ActivityRecommendationBannerImpl } from './components/ActivityRecommendationBanner';
import { SnowConditionsCardImpl } from './components/SnowConditionsCard';
import { SkiResortVideoCardImpl } from './components/SkiResortVideoCard';

export const WEATHER_COMPONENTS: ReactCatalogComponent[] = [
  CurrentWeatherCardImpl,
  AirQualityGaugeImpl,
  HourlyForecastChartImpl,
  MultiCityComparisonTableImpl,
  ActivityRecommendationBannerImpl,
  SnowConditionsCardImpl,
  SkiResortVideoCardImpl,
];

const noopAgentHandler = async () => ({});

export const WEATHER_AGENT_FUNCTIONS: AgentFunction[] = [
  new AgentFunction({
    name: 'refreshWeather',
    returnType: 'object',
    schema: z.object({
      name: DynamicStringSchema,
      latitude: DynamicNumberSchema,
      longitude: DynamicNumberSchema,
      basePath: DynamicStringSchema.optional(),
      activity: DynamicStringSchema.optional(),
      hoursLimit: DynamicNumberSchema.optional(),
      language: DynamicStringSchema.optional(),
    }),
    handler: noopAgentHandler,
    description: 'Refreshes Open-Meteo weather and AQI data via MCP refresh/action.',
  }),
  new AgentFunction({
    name: 'switchUnit',
    returnType: 'object',
    schema: z.object({
      currentUnit: DynamicStringSchema.optional(),
    }),
    handler: noopAgentHandler,
    description: 'Toggles display temperature units between °C and °F.',
  }),
  new AgentFunction({
    name: 'setForecastHours',
    returnType: 'object',
    schema: z.object({
      hoursLimit: DynamicNumberSchema,
      language: DynamicStringSchema.optional(),
    }),
    handler: noopAgentHandler,
    description: 'Updates the hourly forecast chart horizon (e.g. 3h / 12h / 24h).',
  }),
  new AgentFunction({
    name: 'focusCity',
    returnType: 'object',
    schema: z.object({
      city: DynamicStringSchema,
      latitude: DynamicNumberSchema,
      longitude: DynamicNumberSchema,
      language: DynamicStringSchema.optional(),
    }),
    handler: noopAgentHandler,
    description: 'Selects a city from the comparison table and refreshes its live details via MCP.',
  }),
];

export function createWeatherCatalog(): Catalog<ReactCatalogComponent, FunctionApi> {
  const base = new Catalog<ReactCatalogComponent, FunctionApi>(
    WEATHER_CATALOG_ID,
    '1.0',
    WEATHER_COMPONENTS,
    [],
    {
      title: 'Meteo Open-Meteo Weather Catalog',
      description: 'Reusable weather, air quality, forecast chart, and comparison components.',
    },
  );
  return base.copyWith({ agentFunctions: WEATHER_AGENT_FUNCTIONS });
}
