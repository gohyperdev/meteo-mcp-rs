use crate::a2ui::{
    A2UI_VERSION, ActivityKind, Language, TimeframeKind, WeatherIntent,
    build_focus_city_delta_messages, build_refresh_delta_messages,
    compose_comparison_a2ui_with_video, compose_single_city_a2ui_with_video,
};
use crate::open_meteo::{GeoLocation, OpenMeteoClient, WeatherReport};
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

pub const DASHBOARD_HTML: &str = include_str!("../ui/dashboard.html");
pub const UI_RESOURCE_URI: &str = "ui://meteo/dashboard";
pub const A2UI_HTML: &str = include_str!("../ui-a2ui/dist/index.html");
pub const A2UI_RESOURCE_URI: &str = "ui://meteo/a2ui-host";
pub const UI_MIME_TYPE: &str = "text/html;profile=mcp-app";

#[derive(Clone)]
pub struct MeteoServer {
    client: Arc<OpenMeteoClient>,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WeatherQuery {
    #[schemars(description = "City name, e.g. Warsaw, Krakow, Gdansk")]
    pub city: String,
    #[schemars(description = "Language for geocoded place and country names: pl (default) or en")]
    pub language: Option<Language>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CoordsQuery {
    #[schemars(description = "Location name displayed in the UI panel")]
    pub name: String,
    #[schemars(description = "Latitude")]
    pub latitude: f64,
    #[schemars(description = "Longitude")]
    pub longitude: f64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AdaptiveWeatherQuery {
    #[schemars(description = "Single city name, e.g. Warsaw or Tokyo")]
    pub city: Option<String>,
    #[schemars(
        description = "List of 2-6 city names for comparison, e.g. [\"Gdansk\", \"Krakow\", \"Zakopane\"]"
    )]
    pub cities: Option<Vec<String>>,
    #[schemars(description = "UI composition intent: standard, activity, or compare")]
    pub intent: Option<WeatherIntent>,
    #[schemars(
        description = "Outdoor activity context when intent is activity: running, cycling, walking, skiing, or winter_hiking"
    )]
    pub activity: Option<ActivityKind>,
    #[schemars(
        description = "Hourly forecast chart horizon (1..=48), defaults to 12 for skiing/winter_hiking, 3 for running/cycling/walking, and 24 for standard"
    )]
    pub hours: Option<u32>,
    #[schemars(description = "Comparison timeframe: now, today, or weekend")]
    pub timeframe: Option<TimeframeKind>,
    #[schemars(
        description = "UI language: pl (default) or en. Applies to geocoded place names, all server-composed text and A2UI component labels, and is preserved across interactive refreshes."
    )]
    pub language: Option<Language>,
    #[schemars(
        description = "Optional YouTube video/live URL or 11-char video ID (e.g. ski resort slope webcam) to embed in the A2UI surface"
    )]
    pub youtube_url: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2uiActionQuery {
    #[serde(rename = "surfaceId")]
    #[schemars(description = "Target A2UI surface identifier")]
    pub surface_id: String,
    #[serde(rename = "functionCallId")]
    #[schemars(description = "A2UI functionCallId to correlate agentFunctionResponse")]
    pub function_call_id: String,
    #[schemars(
        description = "Catalog function name (refreshWeather, setForecastHours, focusCity)"
    )]
    pub call: String,
    #[serde(default)]
    #[schemars(
        description = "Resolved function arguments from the A2UI renderer (may include `language`: pl or en, bound to /prefs/language)"
    )]
    pub args: Value,
}

fn ui_tool_meta(resource_uri: &str, visibility: &[&str]) -> MetaObject {
    let mut map = serde_json::Map::new();
    map.insert(
        "ui".into(),
        json!({
            "resourceUri": resource_uri,
            "visibility": visibility,
        }),
    );
    map.insert("ui/resourceUri".into(), json!(resource_uri));
    MetaObject(map)
}

fn report_tool_result(
    summary: String,
    report: &WeatherReport,
    include_ui_uri: bool,
) -> Result<CallToolResult, McpError> {
    let report_json = serde_json::to_value(report).map_err(|e| {
        McpError::internal_error(format!("Failed to serialize weather report: {e}"), None)
    })?;

    let mut meta_map = serde_json::Map::new();
    if include_ui_uri {
        meta_map.insert(
            "ui".into(),
            json!({
                "resourceUri": UI_RESOURCE_URI
            }),
        );
    }
    meta_map.insert("structuredData".into(), report_json.clone());

    let mut result = CallToolResult::success(vec![ContentBlock::text(summary)]);
    result.structured_content = Some(report_json);
    result.meta = Some(MetaObject(meta_map));
    Ok(result)
}

fn a2ui_tool_result(
    summary: String,
    a2ui_messages: Vec<Value>,
    include_ui_uri: bool,
) -> CallToolResult {
    let payload = json!({
        "a2uiVersion": A2UI_VERSION,
        "a2uiMessages": a2ui_messages,
    });

    let mut meta_map = serde_json::Map::new();
    if include_ui_uri {
        meta_map.insert(
            "ui".into(),
            json!({
                "resourceUri": A2UI_RESOURCE_URI
            }),
        );
    }
    meta_map.insert("structuredData".into(), payload.clone());

    let mut result = CallToolResult::success(vec![ContentBlock::text(summary)]);
    result.structured_content = Some(payload);
    result.meta = Some(MetaObject(meta_map));
    result
}

#[tool_router]
impl MeteoServer {
    pub fn new() -> Self {
        Self::with_client(OpenMeteoClient::new())
    }

    pub fn with_client(client: OpenMeteoClient) -> Self {
        let mut tool_router = Self::tool_router();
        if let Some(route) = tool_router.map.get_mut("get_weather_dashboard") {
            route.attr.meta = Some(ui_tool_meta(UI_RESOURCE_URI, &["model", "app"]));
            route.attr.annotations = Some(
                ToolAnnotations::with_title("Weather & Air Quality Forecast")
                    .read_only(true)
                    .idempotent(true)
                    .open_world(true),
            );
        }
        if let Some(route) = tool_router.map.get_mut("refresh_by_coords") {
            route.attr.meta = Some(ui_tool_meta(UI_RESOURCE_URI, &["app"]));
            route.attr.annotations = Some(
                ToolAnnotations::with_title("Refresh Weather by Coordinates")
                    .read_only(true)
                    .idempotent(true)
                    .open_world(true),
            );
        }
        if let Some(route) = tool_router.map.get_mut("get_adaptive_weather") {
            route.attr.meta = Some(ui_tool_meta(A2UI_RESOURCE_URI, &["model", "app"]));
            route.attr.annotations = Some(
                ToolAnnotations::with_title("Adaptive A2UI 1.0 Weather Composer")
                    .read_only(true)
                    .idempotent(true)
                    .open_world(true),
            );
        }
        if let Some(route) = tool_router.map.get_mut("a2ui_weather_action") {
            route.attr.meta = Some(ui_tool_meta(A2UI_RESOURCE_URI, &["app"]));
            route.attr.annotations = Some(
                ToolAnnotations::with_title("Handle Interactive A2UI Weather Action")
                    .read_only(true)
                    .idempotent(true)
                    .open_world(true),
            );
        }

        Self {
            client: Arc::new(client),
            tool_router,
        }
    }

    #[tool(
        name = "get_weather_dashboard",
        description = "Fetches the full weather forecast with air quality (AQI) and opens the interactive MCP App weather dashboard. Optional `language` (pl default, or en) controls geocoded place names."
    )]
    async fn get_weather_dashboard(
        &self,
        Parameters(query): Parameters<WeatherQuery>,
    ) -> Result<CallToolResult, McpError> {
        let language = query.language.unwrap_or_default();
        let report = self
            .client
            .get_full_report_with_language(&query.city, language.code())
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let temp = &report.current["temperature_2m"];
        let wind = &report.current["wind_speed_10m"];
        let aqi = &report.air_quality["european_aqi"];

        let summary = format!(
            "Current weather for {}: {}°C, wind {} km/h, EU Air Quality Index: {}. Opened the interactive hourly and 7-day forecast dashboard.",
            report.location.name, temp, wind, aqi
        );

        report_tool_result(summary, &report, true)
    }

    #[tool(
        name = "refresh_by_coords",
        description = "Refreshes weather data for the given coordinates (invoked directly by the app UI)."
    )]
    async fn refresh_by_coords(
        &self,
        Parameters(coords): Parameters<CoordsQuery>,
    ) -> Result<CallToolResult, McpError> {
        let loc = GeoLocation {
            name: coords.name,
            country: None,
            latitude: coords.latitude,
            longitude: coords.longitude,
            timezone: None,
        };

        let report = self
            .client
            .get_report_by_coords(loc)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let summary = format!(
            "Weather data refreshed for {} ({:.2}, {:.2}).",
            report.location.name, report.location.latitude, report.location.longitude
        );

        report_tool_result(summary, &report, false)
    }

    #[tool(
        name = "get_adaptive_weather",
        description = "Composes an intent-driven A2UI 1.0 generative weather interface (activity readiness like running, multi-city comparison, or focused forecast) rendered in the A2UI MCP App host. Set `language` to en for an English UI (default pl)."
    )]
    async fn get_adaptive_weather(
        &self,
        Parameters(query): Parameters<AdaptiveWeatherQuery>,
    ) -> Result<CallToolResult, McpError> {
        let mut city_list: Vec<String> = query
            .cities
            .unwrap_or_default()
            .into_iter()
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect();

        if city_list.is_empty()
            && let Some(single) = query
                .city
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
        {
            city_list.push(single.to_string());
        }

        if city_list.is_empty() {
            return Err(McpError::invalid_params(
                "Provide either `city` or `cities`",
                None,
            ));
        }

        let language = query.language.unwrap_or_default();
        let resolved_intent = match query.intent {
            Some(i) => i,
            None if city_list.len() > 1 => WeatherIntent::Compare,
            None if query.activity.is_some() => WeatherIntent::Activity,
            None => WeatherIntent::Standard,
        };

        if resolved_intent == WeatherIntent::Compare && city_list.len() > 1 {
            let reports = self
                .client
                .get_multi_city_reports_with_language(&city_list, language.code())
                .await
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;

            let timeframe = query.timeframe.unwrap_or_default();
            let messages = compose_comparison_a2ui_with_video(
                &reports,
                timeframe,
                language,
                query.youtube_url.as_deref(),
            );
            let names: Vec<&str> = reports.iter().map(|r| r.location.name.as_str()).collect();
            let summary = format!(
                "Composed A2UI 1.0 comparison ({}) for: {}.",
                timeframe.label(language),
                names.join(", ")
            );
            return Ok(a2ui_tool_result(summary, messages, true));
        }

        let report = self
            .client
            .get_full_report_with_language(&city_list[0], language.code())
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let activity = query.activity.unwrap_or_default();
        let messages = compose_single_city_a2ui_with_video(
            &report,
            resolved_intent,
            activity,
            query.hours,
            language,
            query.youtube_url.as_deref(),
        );

        let temp = &report.current["temperature_2m"];
        let aqi = &report.air_quality["european_aqi"];
        let summary = match resolved_intent {
            WeatherIntent::Activity => format!(
                "Composed A2UI 1.0 {} readiness view for {} ({}°C, EU AQI: {}).",
                activity.display(language),
                report.location.name,
                temp,
                aqi
            ),
            WeatherIntent::Standard | WeatherIntent::Compare => format!(
                "Composed A2UI 1.0 weather view for {} ({}°C, EU AQI: {}).",
                report.location.name, temp, aqi
            ),
        };

        Ok(a2ui_tool_result(summary, messages, true))
    }

    #[tool(
        name = "a2ui_weather_action",
        description = "Handles bidirectional A2UI 1.0 callAgentFunction requests from the A2UI MCP App UI and returns updateDataModel deltas."
    )]
    async fn a2ui_weather_action(
        &self,
        Parameters(action): Parameters<A2uiActionQuery>,
    ) -> Result<CallToolResult, McpError> {
        let language = Language::from_value(action.args.get("language"));
        let messages = match action.call.as_str() {
            "refreshWeather" => {
                let loc = parse_coords_from_args(&action.args, "name")?;
                let base_path = action.args.get("basePath").and_then(Value::as_str);
                let activity = action
                    .args
                    .get("activity")
                    .and_then(|v| serde_json::from_value::<ActivityKind>(v.clone()).ok())
                    .unwrap_or_default();
                let hours_limit = action
                    .args
                    .get("hoursLimit")
                    .and_then(Value::as_u64)
                    .map(|h| h as u32)
                    .unwrap_or(3);
                let report = self
                    .client
                    .get_report_by_coords(loc)
                    .await
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                build_refresh_delta_messages(
                    &action.surface_id,
                    &action.function_call_id,
                    &report,
                    base_path,
                    activity,
                    hours_limit,
                    language,
                )
            }
            "focusCity" => {
                let loc = parse_coords_from_args(&action.args, "city")?;
                let report = self
                    .client
                    .get_report_by_coords(loc)
                    .await
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                build_focus_city_delta_messages(
                    &action.surface_id,
                    &action.function_call_id,
                    &report,
                    language,
                )
            }
            "setForecastHours" => {
                let hours = action
                    .args
                    .get("hoursLimit")
                    .and_then(Value::as_u64)
                    .unwrap_or(12)
                    .clamp(1, 48);
                vec![
                    json!({
                        "version": A2UI_VERSION,
                        "updateDataModel": {
                            "surfaceId": action.surface_id,
                            "path": "/prefs/hoursLimit",
                            "value": hours,
                        }
                    }),
                    json!({
                        "version": A2UI_VERSION,
                        "agentFunctionResponse": {
                            "functionCallId": action.function_call_id,
                            "value": { "hoursLimit": hours, "language": language.code() },
                        }
                    }),
                ]
            }
            other => {
                vec![json!({
                    "version": A2UI_VERSION,
                    "agentFunctionResponse": {
                        "functionCallId": action.function_call_id,
                        "error": {
                            "code": "UNKNOWN_FUNCTION",
                            "message": format!("Unsupported A2UI weather action: {other}"),
                        }
                    }
                })]
            }
        };

        let summary = format!("Processed A2UI action `{}`.", action.call);
        Ok(a2ui_tool_result(summary, messages, false))
    }
}

fn parse_coords_from_args(args: &Value, name_key: &str) -> Result<GeoLocation, McpError> {
    let name = args
        .get(name_key)
        .or_else(|| args.get("name"))
        .or_else(|| args.get("city"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| McpError::invalid_params("Missing city/location name in args", None))?
        .to_string();
    let latitude = args
        .get("latitude")
        .and_then(Value::as_f64)
        .ok_or_else(|| McpError::invalid_params("Missing numeric latitude in args", None))?;
    let longitude = args
        .get("longitude")
        .and_then(Value::as_f64)
        .ok_or_else(|| McpError::invalid_params("Missing numeric longitude in args", None))?;

    Ok(GeoLocation {
        name,
        country: None,
        latitude,
        longitude,
        timezone: None,
    })
}

impl Default for MeteoServer {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for MeteoServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_protocol_version(ProtocolVersion::V_2025_06_18)
        .with_server_info(Implementation::new(
            "meteo-mcp-rs",
            env!("CARGO_PKG_VERSION"),
        ))
        .with_instructions(
            "Open-Meteo weather server with two interactive MCP App UIs: use get_weather_dashboard for the classic full dashboard, or get_adaptive_weather for intent-driven A2UI 1.0 generative UI (outdoor activity checks, multi-city comparisons, or tailored forecasts).",
        )
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let dashboard = Resource::new(UI_RESOURCE_URI, "Meteo Interactive Dashboard")
            .with_title("Meteo Interactive Dashboard")
            .with_description("Interactive weather forecast and air quality widget")
            .with_mime_type(UI_MIME_TYPE)
            .with_size(DASHBOARD_HTML.len() as u64);

        let a2ui_host = Resource::new(A2UI_RESOURCE_URI, "Meteo A2UI 1.0 Generative Host")
            .with_title("Meteo A2UI 1.0 Generative Host")
            .with_description("Adaptive A2UI 1.0 weather renderer with reusable weather components")
            .with_mime_type(UI_MIME_TYPE)
            .with_size(A2UI_HTML.len() as u64);

        Ok(ListResourcesResult::with_all_items(vec![
            dashboard, a2ui_host,
        ]))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let html = match request.uri.as_str() {
            UI_RESOURCE_URI => DASHBOARD_HTML,
            A2UI_RESOURCE_URI => A2UI_HTML,
            _ => {
                return Err(McpError::resource_not_found(
                    format!("Unknown resource: {}", request.uri),
                    None,
                ));
            }
        };

        let mut ui_meta = serde_json::Map::new();
        if request.uri == A2UI_RESOURCE_URI {
            ui_meta.insert(
                "ui".into(),
                json!({
                    "prefersBorder": true,
                    "csp": {
                        "frameDomains": [
                            "https://www.youtube-nocookie.com",
                            "https://www.youtube.com"
                        ],
                        "resourceDomains": [
                            "https://i.ytimg.com",
                            "https://img.youtube.com"
                        ]
                    }
                }),
            );
        } else {
            ui_meta.insert("ui".into(), json!({ "prefersBorder": true }));
        }

        let contents = ResourceContents::text(html, request.uri)
            .with_mime_type(UI_MIME_TYPE)
            .with_meta(MetaObject(ui_meta));

        Ok(ReadResourceResult::new(vec![contents]).into())
    }
}
