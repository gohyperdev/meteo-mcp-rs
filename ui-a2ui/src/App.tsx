import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { A2uiSurface, type ReactCatalogComponent } from '@a2ui/react';
import {
  MessageProcessor,
  type OutboundMessageListener,
  type ProcessableMessage,
  type SurfaceModel,
} from '@a2ui/web_core';
import { basicCatalog } from '@a2ui/web_core/catalogs/basic/v1';
import { createWeatherCatalog } from './catalog/weatherCatalog';
import { McpAppsBridge, type HostContext, type ToolResultNotification } from './mcp-bridge';
import { DEMO_SCENARIOS, type DemoScenarioKey } from './demoPayloads';
import { resolveLocale, strings } from './catalog/i18n';

function extractA2uiMessages(payload: ToolResultNotification): ProcessableMessage[] | undefined {
  const structured = (payload.structuredContent ?? payload._meta?.structuredData) as
    | { a2uiMessages?: unknown }
    | undefined;
  if (structured && Array.isArray(structured.a2uiMessages)) {
    return structured.a2uiMessages as ProcessableMessage[];
  }
  return undefined;
}

export function App() {
  const bridgeRef = useRef<McpAppsBridge | null>(null);
  const processorRef = useRef<MessageProcessor<ReactCatalogComponent> | null>(null);

  const [surfaces, setSurfaces] = useState<SurfaceModel<ReactCatalogComponent>[]>([]);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [isMcpHost, setIsMcpHost] = useState(false);
  const [busy, setBusy] = useState(false);
  const [displayMode, setDisplayMode] = useState<'inline' | 'fullscreen'>('inline');
  const [activeDemo, setActiveDemo] = useState<DemoScenarioKey>('kasprowy-ski');
  const localeRef = useRef<'pl' | 'en'>('pl');

  const applyMessages = useCallback((messages: ProcessableMessage[]) => {
    const processor = processorRef.current;
    if (!processor || messages.length === 0) return;

    // Reset existing surfaces when a fresh createSurface arrives
    const createsNew = messages.some(
      (m) => typeof m === 'object' && m !== null && 'createSurface' in m,
    );
    if (createsNew) {
      for (const existingId of Array.from(processor.getSurfaces().keys())) {
        processor.processMessages({
          version: '1.0',
          deleteSurface: { surfaceId: existingId },
        });
      }
    }

    const errors = processor.processMessagesWithErrors(messages);
    const firstSurface = processor.getSurfaces().values().next().value;
    localeRef.current = resolveLocale(firstSurface?.dataModel.get('/prefs/language'));
    if (errors.length > 0) {
      setErrorMsg(errors[0].error.message);
    } else {
      setErrorMsg(null);
    }
    setSurfaces(Array.from(processor.getSurfaces().values()));
  }, []);

  const handleOutbound: OutboundMessageListener = useMemo(
    () => async (msg) => {
      const processor = processorRef.current;
      const bridge = bridgeRef.current;
      if (!processor) return;

      if ('callAgentFunction' in msg) {
        const { surfaceId, functionCallId, callFunction } = msg.callAgentFunction;
        const callName = String(callFunction?.['@call'] ?? callFunction?.call ?? '');
        const args = (callFunction?.args ?? {}) as Record<string, unknown>;

        // Instant local unit toggle works in both MCP Host and standalone preview
        if (callName === 'switchUnit') {
          const surface = processor.getSurface(surfaceId);
          const current = surface?.dataModel.get('/prefs/unit');
          const nextUnit = current === 'F' ? 'C' : 'F';
          processor.processMessages([
            {
              version: '1.0',
              updateDataModel: { surfaceId, path: '/prefs/unit', value: nextUnit },
            },
            {
              version: '1.0',
              agentFunctionResponse: { functionCallId, value: { unit: nextUnit } },
            },
          ]);
          return;
        }

        if (bridge?.isConnected) {
          setBusy(true);
          setErrorMsg(null);
          try {
            const res = await bridge.callTool('a2ui_weather_action', {
              surfaceId,
              functionCallId,
              call: callName,
              args,
            });
            const incoming = extractA2uiMessages(res);
            if (incoming) {
              applyMessages(incoming);
            } else {
              processor.processMessages({
                version: '1.0',
                agentFunctionResponse: { functionCallId, value: { ok: true } },
              });
            }
          } catch (err) {
            const message =
              err instanceof Error ? err.message : strings(localeRef.current).toolCallError;
            setErrorMsg(message);
            processor.processMessages({
              version: '1.0',
              agentFunctionResponse: {
                functionCallId,
                error: { code: 'MCP_TOOL_ERROR', message },
              },
            });
          } finally {
            setBusy(false);
          }
          return;
        }

        // Standalone preview fallback when opened directly in a browser
        if (callName === 'setForecastHours') {
          const hours = Number(args.hoursLimit ?? 12);
          processor.processMessages([
            {
              version: '1.0',
              updateDataModel: { surfaceId, path: '/prefs/hoursLimit', value: hours },
            },
            {
              version: '1.0',
              agentFunctionResponse: { functionCallId, value: { hoursLimit: hours } },
            },
          ]);
          return;
        }

        if (callName === 'focusCity') {
          const surface = processor.getSurface(surfaceId);
          const rows = (surface?.dataModel.get('/comparisonRows') ?? []) as Array<
            Record<string, unknown>
          >;
          const match = rows.find((r) => r.city === args.city);
          if (match) {
            processor.processMessages([
              {
                version: '1.0',
                updateDataModel: {
                  surfaceId,
                  path: '/focused',
                  value: {
                    city: match.city,
                    country: match.country ?? '',
                    coordinatesLabel: `${Number(match.latitude).toFixed(3)}°, ${Number(match.longitude).toFixed(3)}°`,
                    temperatureC: match.tempMaxC,
                    apparentTemperatureC: Number(match.tempMaxC) - 1.5,
                    windSpeedKmh: match.windMaxKmh,
                    humidityPct: 68,
                    pressureHpa: 1015,
                    precipitationMm: match.precipitationSumMm,
                    weatherCode: match.weatherCode,
                    snow:
                      typeof match.snowDepthCm === 'number'
                        ? {
                            locationName: match.city,
                            snowDepthCm: match.snowDepthCm,
                            snowfall24hCm: match.snowfallSumCm ?? 0,
                            snowfall7dCm: Number(match.snowfallSumCm ?? 0) * 2,
                            windGustsKmh: match.windMaxKmh,
                            slopeRating:
                              Number(match.snowDepthCm) >= 40
                                ? 'Świetna baza śnieżna'
                                : 'Dobre warunki śnieżne',
                            slopeTone: 'good',
                            liftStatus: 'Wyciągi bezpieczne',
                            liftTone: 'good',
                          }
                        : {},
                    video: match.videoId
                      ? {
                          videoId: match.videoId,
                          resortName: match.resortName ?? match.city,
                          title: match.videoTitle ?? `Podgląd stoku: ${String(match.city)}`,
                          badgeLabel: 'Ośrodek narciarski · YouTube',
                        }
                      : { videoId: '' },
                  },
                },
              },
              {
                version: '1.0',
                agentFunctionResponse: { functionCallId, value: { focused: match.city } },
              },
            ]);
            return;
          }
        }

        processor.processMessages({
          version: '1.0',
          agentFunctionResponse: { functionCallId, value: { ok: true, mode: 'standalone' } },
        });
      }
    },
    [applyMessages],
  );

  if (!processorRef.current) {
    const weatherCatalog = createWeatherCatalog();
    processorRef.current = new MessageProcessor<ReactCatalogComponent>(
      [weatherCatalog as never, basicCatalog as never],
      undefined,
      {
        version: '1.0',
        outboundListener: handleOutbound,
        unifiedOutbound: true,
        reportErrorsOnly: true,
      },
    );
  }

  useEffect(() => {
    const processor = processorRef.current!;
    const subCreated = processor.onSurfaceCreated(() => {
      setSurfaces(Array.from(processor.getSurfaces().values()));
    });
    const subDeleted = processor.onSurfaceDeleted(() => {
      setSurfaces(Array.from(processor.getSurfaces().values()));
    });

    const applyHostContext = (ctx: HostContext) => {
      if (ctx.theme === 'dark' || ctx.theme === 'light') {
        document.documentElement.setAttribute('data-theme', ctx.theme);
      }
      if (ctx.displayMode === 'inline' || ctx.displayMode === 'fullscreen') {
        setDisplayMode(ctx.displayMode);
      }
    };

    const bridge = new McpAppsBridge({
      onToolResult: (payload) => {
        setIsMcpHost(true);
        if (payload.isError) {
          const msg = payload.content?.[0]?.text ?? strings(localeRef.current).toolReturnedError;
          setErrorMsg(msg);
          return;
        }
        const incoming = extractA2uiMessages(payload);
        if (incoming) {
          applyMessages(incoming);
        }
      },
      onHostContextChanged: (ctx) => {
        setIsMcpHost(true);
        applyHostContext(ctx);
      },
    });

    bridgeRef.current = bridge;
    const stopBridge = bridge.start();

    const onOpenLink = (e: Event) => {
      const url = (e as CustomEvent<string>).detail;
      if (typeof url === 'string' && url.startsWith('https://')) {
        void bridge.openLink(url);
      }
    };
    window.addEventListener('meteo:open-link', onOpenLink);

    // If not embedded in an MCP host, load standalone preview scenario after short grace period
    const standaloneTimer = window.setTimeout(() => {
      if (!bridge.isConnected && processor.getSurfaces().size === 0) {
        applyMessages(DEMO_SCENARIOS['kasprowy-ski'].messages);
      }
    }, 350);

    return () => {
      window.clearTimeout(standaloneTimer);
      window.removeEventListener('meteo:open-link', onOpenLink);
      stopBridge();
      subCreated.unsubscribe();
      subDeleted.unsubscribe();
    };
  }, [applyMessages]);

  const handleToggleDisplayMode = async () => {
    const next = displayMode === 'fullscreen' ? 'inline' : 'fullscreen';
    const accepted = await bridgeRef.current?.requestDisplayMode(next);
    if (accepted) {
      setDisplayMode(accepted);
    }
  };

  const t = strings(localeRef.current);

  return (
    <main className="app-shell">
      <header className="app-topbar">
        <span className="brand-pill">
          <span>A2UI 1.0</span>
          <span>·</span>
          <span>{isMcpHost ? (busy ? t.syncing : 'MCP App Live') : t.previewMode}</span>
        </span>

        <div className="topbar-controls">
          {!isMcpHost ? (
            (Object.keys(DEMO_SCENARIOS) as DemoScenarioKey[]).map((key) => (
              <button
                key={key}
                type="button"
                className={`ui-btn ${activeDemo === key ? 'active' : ''}`}
                onClick={() => {
                  setActiveDemo(key);
                  applyMessages(DEMO_SCENARIOS[key].messages);
                }}
              >
                {DEMO_SCENARIOS[key].label}
              </button>
            ))
          ) : (
            <button type="button" className="ui-btn" onClick={() => void handleToggleDisplayMode()}>
              {displayMode === 'fullscreen' ? t.collapse : t.fullscreen}
            </button>
          )}
        </div>
      </header>

      {errorMsg ? <div className="error-banner">{errorMsg}</div> : null}

      <section className="surface-host" aria-live="polite">
        {surfaces.length === 0 ? (
          <div className="empty-state">
            {t.waiting}
          </div>
        ) : (
          surfaces.map((surface) => <A2uiSurface key={surface.id} surface={surface} />)
        )}
      </section>
    </main>
  );
}
