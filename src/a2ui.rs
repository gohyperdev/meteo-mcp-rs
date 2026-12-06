use crate::open_meteo::WeatherReport;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

pub const A2UI_VERSION: &str = "1.0";
pub const WEATHER_CATALOG_ID: &str = "https://meteo-a2ui.dev/catalogs/weather/v1_0/catalog.json";
pub const BASIC_CATALOG_ID: &str =
    "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WeatherIntent {
    /// Full weather view: CurrentWeatherCard + AirQualityGauge (if available) + HourlyForecastChart.
    #[default]
    Standard,
    /// Outdoor activity readiness view: ActivityRecommendationBanner + AirQualityGauge + short-horizon HourlyForecastChart.
    Activity,
    /// Multi-city comparison view: MultiCityComparisonTable + CurrentWeatherCard per city.
    Compare,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    #[default]
    Running,
    Cycling,
    Walking,
}

impl ActivityKind {
    pub fn as_context_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Cycling => "cycling",
            Self::Walking => "walking",
        }
    }

    pub fn display_pl(self) -> &'static str {
        match self {
            Self::Running => "Bieganie",
            Self::Cycling => "Rower",
            Self::Walking => "Spacer",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeframeKind {
    #[default]
    Now,
    Today,
    Weekend,
}

impl TimeframeKind {
    pub fn label_pl(self) -> &'static str {
        match self {
            Self::Now => "Warunki bieżące",
            Self::Today => "Prognoza na dziś",
            Self::Weekend => "Porównanie weekendowe",
        }
    }
}

fn transliterate_char(ch: char) -> Option<&'static str> {
    match ch {
        'ą' | 'Ą' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => Some("a"),
        'ć' | 'Ć' | 'ç' | 'č' => Some("c"),
        'ę' | 'Ę' | 'è' | 'é' | 'ê' | 'ë' => Some("e"),
        'ł' | 'Ł' => Some("l"),
        'ń' | 'Ń' | 'ñ' => Some("n"),
        'ó' | 'Ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' => Some("o"),
        'ś' | 'Ś' | 'š' => Some("s"),
        'ź' | 'Ź' | 'ż' | 'Ż' | 'ž' => Some("z"),
        'ù' | 'ú' | 'û' | 'ü' => Some("u"),
        'ý' | 'ÿ' => Some("y"),
        'ß' => Some("ss"),
        _ => None,
    }
}

fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if let Some(mapped) = transliterate_char(ch) {
            out.push_str(mapped);
            prev_dash = false;
        } else if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "location".to_string()
    } else {
        trimmed.to_string()
    }
}

fn num(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

fn format_coords_label(report: &WeatherReport) -> String {
    let tz = report.location.timezone.as_deref().unwrap_or("UTC");
    format!(
        "{:.3}°, {:.3}° · {}",
        report.location.latitude, report.location.longitude, tz
    )
}

fn build_aqi_data(report: &WeatherReport) -> Option<Value> {
    let aqi = num(&report.air_quality, "european_aqi")?;
    let pm25 = num(&report.air_quality, "pm2_5");
    let pm10 = num(&report.air_quality, "pm10");

    let (rating, advice) = if aqi <= 20.0 {
        (
            "Dobra",
            "Czyste powietrze — bez ograniczeń dla aktywności na zewnątrz.",
        )
    } else if aqi <= 40.0 {
        (
            "Umiarkowana",
            "Akceptowalna jakość powietrza dla większości osób.",
        )
    } else if aqi <= 60.0 {
        (
            "Dostateczna",
            "Przy dłuższym wysiłku wrażliwe osoby mogą odczuć dyskomfort.",
        )
    } else {
        (
            "Zła",
            "Wysokie stężenie pyłów — rozważ trening w pomieszczeniu.",
        )
    };

    Some(json!({
        "european_aqi": aqi,
        "pm2_5": pm25,
        "pm10": pm10,
        "rating": rating,
        "advice": advice,
    }))
}

fn evaluate_activity_advice(
    report: &WeatherReport,
    activity: ActivityKind,
    hours_limit: u32,
) -> Value {
    let temp = num(&report.current, "temperature_2m").unwrap_or(10.0);
    let wind = num(&report.current, "wind_speed_10m").unwrap_or(0.0);
    let precip = num(&report.current, "precipitation").unwrap_or(0.0);
    let aqi = num(&report.air_quality, "european_aqi");

    let max_precip_prob = report
        .hourly
        .get("precipitation_probability")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .take(hours_limit as usize)
                .filter_map(Value::as_f64)
                .fold(0.0_f64, f64::max)
        })
        .unwrap_or(0.0);

    let (verdict, headline) = if aqi.is_some_and(|v| v > 60.0) || wind > 45.0 || precip > 3.0 {
        (
            "avoid",
            format!("{}: lepiej przełożyć trening", activity.display_pl()),
        )
    } else if aqi.is_some_and(|v| v > 40.0) || max_precip_prob >= 60.0 || wind > 28.0 || temp < -5.0
    {
        (
            "caution",
            format!("{}: warunki wymagają ostrożności", activity.display_pl()),
        )
    } else {
        (
            "recommended",
            format!("{}: dobre warunki na wyjście", activity.display_pl()),
        )
    };

    let aqi_part = match aqi {
        Some(v) => format!("EU AQI {}", v.round() as i64),
        None => "brak danych AQI".to_string(),
    };

    let summary = format!(
        "{}: {:.1}°C, wiatr {:.0} km/h, {}, maks. szansa opadów w ciągu {}h: {:.0}%.",
        report.location.name, temp, wind, aqi_part, hours_limit, max_precip_prob
    );

    json!({
        "verdict": verdict,
        "headline": headline,
        "summary": summary,
    })
}

fn build_current_card_component(id: &str, base_path: &str, interactive: bool) -> Value {
    let mut obj = json!({
        "id": id,
        "component": "CurrentWeatherCard",
        "city": { "@path": format!("{base_path}/location/name") },
        "country": { "@path": format!("{base_path}/location/country") },
        "coordinatesLabel": { "@path": format!("{base_path}/location/coordinatesLabel") },
        "unit": { "@path": "/prefs/unit" },
        "temperatureC": { "@path": format!("{base_path}/current/temperature_2m") },
        "apparentTemperatureC": { "@path": format!("{base_path}/current/apparent_temperature") },
        "windSpeedKmh": { "@path": format!("{base_path}/current/wind_speed_10m") },
        "humidityPct": { "@path": format!("{base_path}/current/relative_humidity_2m") },
        "pressureHpa": { "@path": format!("{base_path}/current/surface_pressure") },
        "precipitationMm": { "@path": format!("{base_path}/current/precipitation") },
        "weatherCode": { "@path": format!("{base_path}/current/weather_code") },
    });

    if interactive {
        let map = obj.as_object_mut().expect("object literal");
        map.insert(
            "onToggleUnit".into(),
            json!({
                "functionCall": {
                    "@call": "switchUnit",
                    "args": { "currentUnit": { "@path": "/prefs/unit" } }
                }
            }),
        );
        let mut refresh_args = json!({
            "name": { "@path": format!("{base_path}/location/name") },
            "latitude": { "@path": format!("{base_path}/location/latitude") },
            "longitude": { "@path": format!("{base_path}/location/longitude") }
        });
        if !base_path.is_empty() {
            refresh_args["basePath"] = json!(base_path);
        }
        map.insert(
            "onRefresh".into(),
            json!({
                "functionCall": {
                    "@call": "refreshWeather",
                    "args": refresh_args
                }
            }),
        );
    }

    obj
}

fn build_city_data_node(report: &WeatherReport) -> Value {
    json!({
        "location": {
            "name": report.location.name,
            "country": report.location.country.as_deref().unwrap_or(""),
            "latitude": report.location.latitude,
            "longitude": report.location.longitude,
            "coordinatesLabel": format_coords_label(report),
        },
        "current": report.current,
    })
}

/// Composes an A2UI 1.0 surface tailored to the user's intent for a single location.
pub fn compose_single_city_a2ui(
    report: &WeatherReport,
    intent: WeatherIntent,
    activity: ActivityKind,
    hours_limit: Option<u32>,
) -> Vec<Value> {
    let aqi_data = build_aqi_data(report);
    let effective_hours = hours_limit
        .unwrap_or(match intent {
            WeatherIntent::Activity => 3,
            WeatherIntent::Standard | WeatherIntent::Compare => 24,
        })
        .clamp(1, 48);

    let city_slug = slugify(&report.location.name);
    let mut components = Vec::new();
    let mut children = Vec::new();

    match intent {
        WeatherIntent::Activity => {
            children.push("activity_banner".to_string());
            components.push(json!({
                "id": "activity_banner",
                "component": "ActivityRecommendationBanner",
                "activity": format!("{} · {}", activity.display_pl(), report.location.name),
                "verdict": { "@path": "/advice/verdict" },
                "headline": { "@path": "/advice/headline" },
                "summary": { "@path": "/advice/summary" },
                "unit": { "@path": "/prefs/unit" },
                "primaryActionLabel": "Odśwież dane",
                "primaryAction": {
                    "functionCall": {
                        "@call": "refreshWeather",
                        "args": {
                            "name": { "@path": "/location/name" },
                            "latitude": { "@path": "/location/latitude" },
                            "longitude": { "@path": "/location/longitude" },
                            "activity": { "@path": "/prefs/activity" },
                            "hoursLimit": { "@path": "/prefs/hoursLimit" }
                        }
                    }
                },
                "secondaryActionLabel": "Przełącz °C / °F",
                "secondaryAction": {
                    "functionCall": {
                        "@call": "switchUnit",
                        "args": { "currentUnit": { "@path": "/prefs/unit" } }
                    }
                }
            }));

            if aqi_data.is_some() {
                children.push("air_quality_gauge".to_string());
                components.push(json!({
                    "id": "air_quality_gauge",
                    "component": "AirQualityGauge",
                    "locationName": { "@path": "/location/name" },
                    "europeanAqi": { "@path": "/airQuality/european_aqi" },
                    "pm25": { "@path": "/airQuality/pm2_5" },
                    "pm10": { "@path": "/airQuality/pm10" },
                    "activityContext": activity.as_context_str(),
                    "outdoorRating": { "@path": "/airQuality/rating" },
                    "adviceText": { "@path": "/airQuality/advice" }
                }));
            }

            children.push("hourly_chart".to_string());
            components.push(json!({
                "id": "hourly_chart",
                "component": "HourlyForecastChart",
                "title": "Okno pogodowe na trening",
                "hoursLimit": { "@path": "/prefs/hoursLimit" },
                "unit": { "@path": "/prefs/unit" },
                "series": { "@path": "/hourly" },
                "allowRangeSwitch": true,
                "onRangeChange": {
                    "functionCall": {
                        "@call": "setForecastHours",
                        "args": {
                            "hoursLimit": { "@path": "/prefs/hoursLimit" }
                        }
                    }
                }
            }));
        }
        WeatherIntent::Standard | WeatherIntent::Compare => {
            children.push("current_card".to_string());
            components.push(build_current_card_component("current_card", "", true));

            if aqi_data.is_some() {
                children.push("air_quality_gauge".to_string());
                components.push(json!({
                    "id": "air_quality_gauge",
                    "component": "AirQualityGauge",
                    "locationName": { "@path": "/location/name" },
                    "europeanAqi": { "@path": "/airQuality/european_aqi" },
                    "pm25": { "@path": "/airQuality/pm2_5" },
                    "pm10": { "@path": "/airQuality/pm10" },
                    "activityContext": "general",
                    "outdoorRating": { "@path": "/airQuality/rating" },
                    "adviceText": { "@path": "/airQuality/advice" }
                }));
            }

            children.push("hourly_chart".to_string());
            components.push(json!({
                "id": "hourly_chart",
                "component": "HourlyForecastChart",
                "title": "Prognoza godzinowa",
                "hoursLimit": { "@path": "/prefs/hoursLimit" },
                "unit": { "@path": "/prefs/unit" },
                "series": { "@path": "/hourly" },
                "allowRangeSwitch": true,
                "onRangeChange": {
                    "functionCall": {
                        "@call": "setForecastHours",
                        "args": {
                            "hoursLimit": { "@path": "/prefs/hoursLimit" }
                        }
                    }
                }
            }));
        }
    }

    let mut all_components = vec![json!({
        "id": "root",
        "component": "Column",
        "@catalogId": BASIC_CATALOG_ID,
        "children": children,
    })];
    all_components.extend(components);

    let advice = evaluate_activity_advice(report, activity, effective_hours);

    let data_model = json!({
        "prefs": {
            "unit": "C",
            "hoursLimit": effective_hours,
            "activity": activity.as_context_str(),
        },
        "location": {
            "name": report.location.name,
            "country": report.location.country.as_deref().unwrap_or(""),
            "latitude": report.location.latitude,
            "longitude": report.location.longitude,
            "coordinatesLabel": format_coords_label(report),
        },
        "current": report.current,
        "hourly": report.hourly,
        "airQuality": aqi_data.unwrap_or(Value::Null),
        "advice": advice,
    });

    let surface_prefix = match intent {
        WeatherIntent::Activity => "activity",
        WeatherIntent::Standard | WeatherIntent::Compare => "weather",
    };

    vec![json!({
        "version": A2UI_VERSION,
        "createSurface": {
            "surfaceId": format!("{surface_prefix}-{city_slug}"),
            "catalogId": WEATHER_CATALOG_ID,
            "components": all_components,
            "dataModel": data_model,
        }
    })]
}

/// Extracts daily summary indices for weekend or today/now comparison.
fn pick_day_indices(report: &WeatherReport, timeframe: TimeframeKind) -> Vec<usize> {
    let times = report
        .daily
        .get("time")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    if times.is_empty() {
        return vec![];
    }

    if timeframe == TimeframeKind::Weekend {
        // Parse YYYY-MM-DD via Sakamoto's algorithm (0 = Sun, 6 = Sat) without extra dependencies.
        let weekend_indices: Vec<usize> = times
            .iter()
            .enumerate()
            .filter_map(|(idx, val)| {
                let s = val.as_str()?;
                let dow = iso_date_weekday(s)?;
                if dow == 0 || dow == 6 {
                    Some(idx)
                } else {
                    None
                }
            })
            .take(2)
            .collect();
        if !weekend_indices.is_empty() {
            return weekend_indices;
        }
    }

    vec![0]
}

fn iso_date_weekday(date_str: &str) -> Option<u32> {
    let mut parts = date_str.split('-');
    let mut y: i32 = parts.next()?.parse().ok()?;
    let m: i32 = parts.next()?.parse().ok()?;
    let d: i32 = parts.next()?.get(0..2)?.parse().ok()?;
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    if m < 3 {
        y -= 1;
    }
    let idx = (m - 1).clamp(0, 11) as usize;
    let dow = (y + y / 4 - y / 100 + y / 400 + T[idx] + d).rem_euclid(7);
    Some(dow as u32)
}

fn build_comparison_row(report: &WeatherReport, timeframe: TimeframeKind) -> Value {
    let indices = pick_day_indices(report, timeframe);
    let daily = &report.daily;

    let min_temp = indices
        .iter()
        .filter_map(|&i| daily.get("temperature_2m_min")?.get(i)?.as_f64())
        .fold(f64::INFINITY, f64::min);
    let max_temp = indices
        .iter()
        .filter_map(|&i| daily.get("temperature_2m_max")?.get(i)?.as_f64())
        .fold(f64::NEG_INFINITY, f64::max);
    let precip_sum: f64 = indices
        .iter()
        .filter_map(|&i| daily.get("precipitation_sum")?.get(i)?.as_f64())
        .sum();
    let weather_code = indices
        .first()
        .and_then(|&i| daily.get("weather_code")?.get(i)?.as_f64())
        .or_else(|| num(&report.current, "weather_code"))
        .unwrap_or(0.0);

    let fallback_temp = num(&report.current, "temperature_2m").unwrap_or(0.0);
    let temp_min_c = if min_temp.is_finite() {
        min_temp
    } else {
        fallback_temp
    };
    let temp_max_c = if max_temp.is_finite() {
        max_temp
    } else {
        fallback_temp
    };
    let daily_wind_max = if timeframe != TimeframeKind::Now {
        indices
            .iter()
            .filter_map(|&i| daily.get("wind_speed_10m_max")?.get(i)?.as_f64())
            .fold(f64::NEG_INFINITY, f64::max)
    } else {
        f64::NEG_INFINITY
    };
    let wind_max_kmh = if daily_wind_max.is_finite() {
        daily_wind_max
    } else {
        num(&report.current, "wind_speed_10m").unwrap_or(0.0)
    };
    let european_aqi = num(&report.air_quality, "european_aqi");

    json!({
        "id": slugify(&report.location.name),
        "city": report.location.name,
        "country": report.location.country.as_deref().unwrap_or(""),
        "latitude": report.location.latitude,
        "longitude": report.location.longitude,
        "weatherCode": weather_code,
        "tempMinC": temp_min_c,
        "tempMaxC": temp_max_c,
        "precipitationSumMm": precip_sum,
        "windMaxKmh": wind_max_kmh,
        "europeanAqi": european_aqi,
    })
}

/// Composes an A2UI 1.0 multi-city comparison surface with table + per-city cards.
pub fn compose_comparison_a2ui(reports: &[WeatherReport], timeframe: TimeframeKind) -> Vec<Value> {
    let rows: Vec<Value> = reports
        .iter()
        .map(|r| build_comparison_row(r, timeframe))
        .collect();
    let city_nodes: Vec<Value> = reports.iter().map(build_city_data_node).collect();

    let mut children = vec!["comparison_table".to_string()];
    let mut components = vec![json!({
        "id": "comparison_table",
        "component": "MultiCityComparisonTable",
        "title": timeframe.label_pl(),
        "timeframeLabel": reports
            .iter()
            .map(|r| r.location.name.as_str())
            .collect::<Vec<_>>()
            .join(" · "),
        "unit": { "@path": "/prefs/unit" },
        "rows": { "@path": "/comparisonRows" },
        "selectedCityId": { "@path": "/prefs/selectedCity" },
        "onSelectCity": {
            "functionCall": {
                "@call": "focusCity",
                "args": {
                    "city": { "@path": "/prefs/selectedCity" },
                    "latitude": { "@path": "/prefs/selectedCityLat" },
                    "longitude": { "@path": "/prefs/selectedCityLon" }
                }
            }
        }
    })];

    for (idx, _report) in reports.iter().enumerate() {
        let card_id = format!("city_card_{idx}");
        children.push(card_id.clone());
        components.push(build_current_card_component(
            &card_id,
            &format!("/cities/{idx}"),
            true,
        ));
    }

    children.push("focused_hourly".to_string());
    components.push(json!({
        "id": "focused_hourly",
        "component": "HourlyForecastChart",
        "title": { "@path": "/focused/chartTitle" },
        "hoursLimit": { "@path": "/prefs/hoursLimit" },
        "unit": { "@path": "/prefs/unit" },
        "series": { "@path": "/focused/hourly" },
        "allowRangeSwitch": true,
        "onRangeChange": {
            "functionCall": {
                "@call": "setForecastHours",
                "args": {
                    "hoursLimit": { "@path": "/prefs/hoursLimit" }
                }
            }
        }
    }));

    let mut all_components = vec![json!({
        "id": "root",
        "component": "Column",
        "@catalogId": BASIC_CATALOG_ID,
        "children": children,
    })];
    all_components.extend(components);

    let first = reports.first();
    let data_model = json!({
        "prefs": {
            "unit": "C",
            "hoursLimit": 12,
            "selectedCity": first.map(|r| r.location.name.as_str()).unwrap_or(""),
            "selectedCityLat": first.map(|r| r.location.latitude).unwrap_or(0.0),
            "selectedCityLon": first.map(|r| r.location.longitude).unwrap_or(0.0),
        },
        "comparisonRows": rows,
        "cities": city_nodes,
        "focused": {
            "chartTitle": first
                .map(|r| format!("Szczegóły godzinowe: {}", r.location.name))
                .unwrap_or_else(|| "Szczegóły godzinowe".to_string()),
            "hourly": first.map(|r| r.hourly.clone()).unwrap_or_else(|| json!({})),
        },
    });

    vec![json!({
        "version": A2UI_VERSION,
        "createSurface": {
            "surfaceId": "multi-city-comparison",
            "catalogId": WEATHER_CATALOG_ID,
            "components": all_components,
            "dataModel": data_model,
        }
    })]
}

/// Builds `updateDataModel` + `agentFunctionResponse` messages after a `refreshWeather` call.
pub fn build_refresh_delta_messages(
    surface_id: &str,
    function_call_id: &str,
    report: &WeatherReport,
    base_path: Option<&str>,
    activity: ActivityKind,
    hours_limit: u32,
) -> Vec<Value> {
    if let Some(bp) = base_path
        .map(|s| s.trim_matches('/'))
        .filter(|s| !s.is_empty())
    {
        return vec![
            json!({
                "version": A2UI_VERSION,
                "updateDataModel": {
                    "surfaceId": surface_id,
                    "path": format!("/{bp}/current"),
                    "value": report.current,
                }
            }),
            json!({
                "version": A2UI_VERSION,
                "agentFunctionResponse": {
                    "functionCallId": function_call_id,
                    "value": { "refreshed": report.location.name },
                }
            }),
        ];
    }

    let mut messages = vec![
        json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/current",
                "value": report.current,
            }
        }),
        json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/hourly",
                "value": report.hourly,
            }
        }),
    ];

    if let Some(aqi) = build_aqi_data(report) {
        messages.push(json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/airQuality",
                "value": aqi,
            }
        }));
    }

    messages.push(json!({
        "version": A2UI_VERSION,
        "updateDataModel": {
            "surfaceId": surface_id,
            "path": "/advice",
            "value": evaluate_activity_advice(report, activity, hours_limit.clamp(1, 48)),
        }
    }));

    messages.push(json!({
        "version": A2UI_VERSION,
        "agentFunctionResponse": {
            "functionCallId": function_call_id,
            "value": { "refreshed": report.location.name },
        }
    }));

    messages
}

/// Builds `updateDataModel` + `agentFunctionResponse` messages after a `focusCity` action.
pub fn build_focus_city_delta_messages(
    surface_id: &str,
    function_call_id: &str,
    report: &WeatherReport,
) -> Vec<Value> {
    vec![
        json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/prefs/selectedCity",
                "value": report.location.name,
            }
        }),
        json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/focused",
                "value": {
                    "chartTitle": format!("Szczegóły godzinowe: {}", report.location.name),
                    "hourly": report.hourly,
                },
            }
        }),
        json!({
            "version": A2UI_VERSION,
            "agentFunctionResponse": {
                "functionCallId": function_call_id,
                "value": {
                    "city": report.location.name,
                    "temperatureC": report.current["temperature_2m"],
                },
            }
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_meteo::GeoLocation;

    fn sample_report(name: &str, aqi: Option<f64>) -> WeatherReport {
        WeatherReport {
            location: GeoLocation {
                name: name.to_string(),
                country: Some("Poland".to_string()),
                latitude: 52.2297,
                longitude: 21.0122,
                timezone: Some("Europe/Warsaw".to_string()),
            },
            current: json!({
                "temperature_2m": 15.0,
                "apparent_temperature": 14.2,
                "wind_speed_10m": 10.5,
                "relative_humidity_2m": 58,
                "surface_pressure": 1016.0,
                "precipitation": 0.0,
                "weather_code": 1
            }),
            hourly: json!({
                "time": ["2026-12-06T13:00", "2026-12-06T14:00", "2026-12-06T15:00"],
                "temperature_2m": [15.0, 14.5, 13.8],
                "precipitation_probability": [5, 10, 10],
                "weather_code": [1, 2, 2]
            }),
            daily: json!({
                "time": ["2026-12-05", "2026-12-06"],
                "weather_code": [2, 1],
                "temperature_2m_max": [16.0, 15.5],
                "temperature_2m_min": [8.0, 7.2],
                "precipitation_sum": [0.4, 0.0]
            }),
            air_quality: match aqi {
                Some(v) => json!({ "european_aqi": v, "pm2_5": 6.1, "pm10": 11.4 }),
                None => Value::Null,
            },
        }
    }

    #[test]
    fn activity_intent_renders_banner_aqi_and_3h_chart_only() {
        let report = sample_report("Warszawa", Some(19.0));
        let msgs = compose_single_city_a2ui(
            &report,
            WeatherIntent::Activity,
            ActivityKind::Running,
            None,
        );
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0]["version"], "1.0");
        let cs = &msgs[0]["createSurface"];
        let components = cs["components"].as_array().unwrap();
        let types: Vec<&str> = components
            .iter()
            .filter_map(|c| c["component"].as_str())
            .collect();
        assert_eq!(
            types,
            vec![
                "Column",
                "ActivityRecommendationBanner",
                "AirQualityGauge",
                "HourlyForecastChart"
            ]
        );
        assert_eq!(cs["dataModel"]["prefs"]["hoursLimit"], 3);
        assert_eq!(cs["dataModel"]["advice"]["verdict"], "recommended");
    }

    #[test]
    fn compare_intent_renders_table_and_cards_for_each_city() {
        let reports = vec![
            sample_report("Gdańsk", Some(16.0)),
            sample_report("Kraków", Some(42.0)),
            sample_report("Zakopane", Some(19.0)),
        ];
        let msgs = compose_comparison_a2ui(&reports, TimeframeKind::Weekend);
        let cs = &msgs[0]["createSurface"];
        let components = cs["components"].as_array().unwrap();
        let types: Vec<&str> = components
            .iter()
            .filter_map(|c| c["component"].as_str())
            .collect();
        assert_eq!(
            types,
            vec![
                "Column",
                "MultiCityComparisonTable",
                "CurrentWeatherCard",
                "CurrentWeatherCard",
                "CurrentWeatherCard",
                "HourlyForecastChart"
            ]
        );
        assert_eq!(
            cs["dataModel"]["comparisonRows"].as_array().unwrap().len(),
            3
        );
    }

    #[test]
    fn standard_intent_degrades_cleanly_when_aqi_missing() {
        let report = sample_report("Tokio", None);
        let msgs = compose_single_city_a2ui(
            &report,
            WeatherIntent::Standard,
            ActivityKind::Running,
            None,
        );
        let components = msgs[0]["createSurface"]["components"].as_array().unwrap();
        let types: Vec<&str> = components
            .iter()
            .filter_map(|c| c["component"].as_str())
            .collect();
        assert_eq!(
            types,
            vec!["Column", "CurrentWeatherCard", "HourlyForecastChart"]
        );
    }

    #[test]
    fn slugify_handles_polish_diacritics_and_non_latin_without_collision() {
        assert_eq!(slugify("Gdańsk"), "gdansk");
        assert_eq!(slugify("Łódź"), "lodz");
        assert_eq!(slugify("Kraków"), "krakow");
        assert_ne!(slugify("東京"), slugify("大阪"));
    }

    #[test]
    fn refresh_delta_preserves_activity_and_supports_city_card_base_path() {
        let report = sample_report("Kraków", Some(25.0));

        let activity_delta = build_refresh_delta_messages(
            "activity-krakow",
            "call-act",
            &report,
            None,
            ActivityKind::Cycling,
            12,
        );
        let advice_msg = activity_delta
            .iter()
            .find(|m| m["updateDataModel"]["path"] == "/advice")
            .expect("advice delta should exist");
        let headline = advice_msg["updateDataModel"]["value"]["headline"]
            .as_str()
            .unwrap();
        assert!(headline.starts_with("Rower:"));

        let card_delta = build_refresh_delta_messages(
            "multi-city-comparison",
            "call-card",
            &report,
            Some("/cities/1"),
            ActivityKind::Running,
            3,
        );
        assert_eq!(card_delta.len(), 2);
        assert_eq!(
            card_delta[0]["updateDataModel"]["path"],
            "/cities/1/current"
        );
        assert_eq!(
            card_delta[1]["agentFunctionResponse"]["functionCallId"],
            "call-card"
        );
    }
}
