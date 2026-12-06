use crate::open_meteo::WeatherReport;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

pub const A2UI_VERSION: &str = "1.0";
pub const WEATHER_CATALOG_ID: &str = "https://meteo-a2ui.dev/catalogs/weather/v1_0/catalog.json";
pub const BASIC_CATALOG_ID: &str =
    "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

/// UI language for geocoded place names, server-composed text and catalog component labels.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// Polish (default).
    #[default]
    #[serde(alias = "pl-PL", alias = "pl_PL", alias = "polish")]
    Pl,
    /// English.
    #[serde(
        alias = "en-US",
        alias = "en-GB",
        alias = "en_US",
        alias = "en_GB",
        alias = "english"
    )]
    En,
}

impl Language {
    /// ISO 639-1 code used for Open-Meteo geocoding and the `/prefs/language` data model path.
    pub fn code(self) -> &'static str {
        match self {
            Self::Pl => "pl",
            Self::En => "en",
        }
    }

    /// Lenient parse used for A2UI action args (unknown values fall back to Polish).
    pub fn from_value(value: Option<&Value>) -> Self {
        value
            .and_then(|v| serde_json::from_value::<Language>(v.clone()).ok())
            .unwrap_or_default()
    }

    fn pick(self, pl: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Pl => pl,
            Self::En => en,
        }
    }
}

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
    Skiing,
    WinterHiking,
}

impl ActivityKind {
    pub fn as_context_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Cycling => "cycling",
            Self::Walking => "walking",
            Self::Skiing => "skiing",
            Self::WinterHiking => "winter_hiking",
        }
    }

    pub fn display(self, language: Language) -> &'static str {
        match self {
            Self::Running => language.pick("Bieganie", "Running"),
            Self::Cycling => language.pick("Rower", "Cycling"),
            Self::Walking => language.pick("Spacer", "Walking"),
            Self::Skiing => language.pick("Narty / Snowboard", "Skiing / Snowboarding"),
            Self::WinterHiking => language.pick("Góry zimą", "Winter hiking"),
        }
    }

    pub fn is_winter_sport(self) -> bool {
        matches!(self, Self::Skiing | Self::WinterHiking)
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
    pub fn label(self, language: Language) -> &'static str {
        match self {
            Self::Now => language.pick("Warunki bieżące", "Current conditions"),
            Self::Today => language.pick("Prognoza na dziś", "Today's forecast"),
            Self::Weekend => language.pick("Porównanie weekendowe", "Weekend comparison"),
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

fn build_aqi_data(report: &WeatherReport, language: Language) -> Option<Value> {
    let aqi = num(&report.air_quality, "european_aqi")?;
    let pm25 = num(&report.air_quality, "pm2_5");
    let pm10 = num(&report.air_quality, "pm10");

    let (rating, advice) = if aqi <= 20.0 {
        (
            language.pick("Dobra", "Good"),
            language.pick(
                "Czyste powietrze — bez ograniczeń dla aktywności na zewnątrz.",
                "Clean air — no restrictions on outdoor activity.",
            ),
        )
    } else if aqi <= 40.0 {
        (
            language.pick("Umiarkowana", "Fair"),
            language.pick(
                "Akceptowalna jakość powietrza dla większości osób.",
                "Acceptable air quality for most people.",
            ),
        )
    } else if aqi <= 60.0 {
        (
            language.pick("Dostateczna", "Moderate"),
            language.pick(
                "Przy dłuższym wysiłku wrażliwe osoby mogą odczuć dyskomfort.",
                "Sensitive people may feel discomfort during prolonged exertion.",
            ),
        )
    } else {
        (
            language.pick("Zła", "Poor"),
            language.pick(
                "Wysokie stężenie pyłów — rozważ trening w pomieszczeniu.",
                "High particulate levels — consider training indoors.",
            ),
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

fn first_hourly_num(report: &WeatherReport, key: &str) -> Option<f64> {
    report
        .hourly
        .get(key)
        .and_then(Value::as_array)
        .and_then(|arr| arr.iter().find_map(Value::as_f64))
}

fn sum_hourly_num(report: &WeatherReport, key: &str, count: usize) -> f64 {
    report
        .hourly
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| arr.iter().take(count).filter_map(Value::as_f64).sum())
        .unwrap_or(0.0)
}

fn build_snow_data(
    report: &WeatherReport,
    force_include: bool,
    language: Language,
) -> Option<Value> {
    let snow_depth_m = num(&report.current, "snow_depth")
        .or_else(|| first_hourly_num(report, "snow_depth"))
        .unwrap_or(0.0);
    let snow_depth_cm = (snow_depth_m * 100.0).max(0.0);

    let hourly_snowfall_24h = sum_hourly_num(report, "snowfall", 24);
    let daily_snowfall_today = report
        .daily
        .get("snowfall_sum")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let current_snowfall = num(&report.current, "snowfall").unwrap_or(0.0);
    let snowfall_24h_cm = hourly_snowfall_24h
        .max(daily_snowfall_today)
        .max(current_snowfall);

    let snowfall_7d_cm: f64 = report
        .daily
        .get("snowfall_sum")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_f64).sum())
        .unwrap_or(snowfall_24h_cm);

    let has_snow_signal = snow_depth_cm >= 1.0 || snowfall_24h_cm >= 0.2 || snowfall_7d_cm >= 1.0;
    if !force_include && !has_snow_signal {
        return None;
    }

    let freezing_level_m = first_hourly_num(report, "freezing_level_height");
    let visibility_km = first_hourly_num(report, "visibility").map(|v| (v / 1000.0).max(0.0));
    let wind_gusts_kmh = num(&report.current, "wind_gusts_10m")
        .or_else(|| first_hourly_num(report, "wind_gusts_10m"))
        .or_else(|| num(&report.current, "wind_speed_10m"))
        .unwrap_or(0.0);

    let (slope_rating, slope_tone) = if snow_depth_cm >= 40.0 {
        (
            language.pick("Świetna baza śnieżna", "Excellent snow base"),
            "good",
        )
    } else if snow_depth_cm >= 15.0 {
        (
            language.pick("Dobre warunki śnieżne", "Good snow conditions"),
            "good",
        )
    } else if snow_depth_cm >= 1.0 || snowfall_24h_cm >= 2.0 {
        (
            language.pick("Cienka warstwa śniegu", "Thin snow cover"),
            "fair",
        )
    } else {
        (
            language.pick("Brak naturalnej pokrywy", "No natural snowpack"),
            "poor",
        )
    };

    let (lift_status, lift_tone) = if wind_gusts_kmh > 65.0 {
        (
            language.pick("Ryzyko wstrzymania kolei", "Risk of lift hold"),
            "poor",
        )
    } else if wind_gusts_kmh > 45.0 {
        (
            language.pick("Silne porywy na grani", "Strong ridge gusts"),
            "fair",
        )
    } else {
        (
            language.pick("Wyciągi bezpieczne", "Lifts operating normally"),
            "good",
        )
    };

    Some(json!({
        "locationName": report.location.name,
        "snowDepthCm": (snow_depth_cm * 10.0).round() / 10.0,
        "snowfall24hCm": (snowfall_24h_cm * 10.0).round() / 10.0,
        "snowfall7dCm": (snowfall_7d_cm * 10.0).round() / 10.0,
        "freezingLevelM": freezing_level_m.map(f64::round),
        "elevationM": report.elevation.map(f64::round),
        "windGustsKmh": (wind_gusts_kmh * 10.0).round() / 10.0,
        "visibilityKm": visibility_km.map(|v| (v * 10.0).round() / 10.0),
        "slopeRating": slope_rating,
        "slopeTone": slope_tone,
        "liftStatus": lift_status,
        "liftTone": lift_tone,
    }))
}

/// Extracts and validates an 11-character YouTube video ID from a raw ID or standard YouTube URL.
pub fn extract_youtube_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let is_valid_id = |s: &str| {
        s.len() == 11
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };

    if is_valid_id(trimmed) {
        return Some(trimmed.to_string());
    }

    if let Some((_, query)) = trimmed.split_once("v=") {
        let candidate = query.split(['&', '#', '?']).next().unwrap_or("");
        if is_valid_id(candidate) {
            return Some(candidate.to_string());
        }
    }

    for prefix in [
        "youtu.be/",
        "youtube.com/embed/",
        "youtube-nocookie.com/embed/",
        "youtube.com/live/",
        "youtube.com/shorts/",
    ] {
        if let Some((_, tail)) = trimmed.split_once(prefix) {
            let candidate = tail.split(['?', '&', '#', '/']).next().unwrap_or("");
            if is_valid_id(candidate) {
                return Some(candidate.to_string());
            }
        }
    }

    None
}

struct SkiResortPreset {
    slugs: &'static [&'static str],
    lat: f64,
    lon: f64,
    video_id: &'static str,
    resort_name: &'static str,
    title_pl: &'static str,
    title_en: &'static str,
}

const SKI_RESORT_PRESETS: &[SkiResortPreset] = &[
    SkiResortPreset {
        slugs: &["bialka", "kotelnica", "bukowina"],
        lat: 49.3890,
        lon: 20.1050,
        video_id: "eUosdXtIAww",
        resort_name: "Kotelnica Białczańska",
        title_pl: "Białka Tatrzańska — Trasa Nartostrada 4K",
        title_en: "Białka Tatrzańska — Nartostrada Slope Run 4K",
    },
    SkiResortPreset {
        slugs: &["zakopane", "kasprowy", "kuznice"],
        lat: 49.2992,
        lon: 19.9496,
        video_id: "JcggkAPPwhc",
        resort_name: "PKL Kasprowy Wierch",
        title_pl: "Kasprowy Wierch — Dolina Gąsienicowa & Goryczkowa",
        title_en: "Kasprowy Wierch — Gąsienicowa & Goryczkowa Slopes",
    },
    SkiResortPreset {
        slugs: &["szczyrk", "skrzyczne"],
        lat: 49.7189,
        lon: 19.0270,
        video_id: "5YSeRNvnuWM",
        resort_name: "Szczyrk Mountain Resort",
        title_pl: "Szczyrk Mountain Resort — Trasy i warunki na stoku",
        title_en: "Szczyrk Mountain Resort — Slopes & Conditions",
    },
    SkiResortPreset {
        slugs: &["zieleniec", "duszniki"],
        lat: 50.3320,
        lon: 16.3910,
        video_id: "FN7r6WsEm1g",
        resort_name: "Zieleniec Sport Arena",
        title_pl: "Zieleniec Sport Arena — Podgląd ze stoku",
        title_en: "Zieleniec Sport Arena — Slope View",
    },
    SkiResortPreset {
        slugs: &["karpacz", "szklarska", "sniezka"],
        lat: 50.7748,
        lon: 15.7560,
        video_id: "3q2GWyrMOvQ",
        resort_name: "Winterpol Karpacz",
        title_pl: "Karpacz — Stok Winterpol Biały Jar",
        title_en: "Karpacz — Winterpol Biały Jar Slope",
    },
    SkiResortPreset {
        slugs: &["zermatt", "matterhorn", "cervinia"],
        lat: 46.0207,
        lon: 7.7491,
        video_id: "VZ-nf7LUMVQ",
        resort_name: "Zermatt Matterhorn Paradise",
        title_pl: "Zermatt — Zjazd z Matterhorn Glacier Paradise 4K",
        title_en: "Zermatt — Matterhorn Glacier Paradise Descent 4K",
    },
    SkiResortPreset {
        slugs: &["livigno", "carosello", "mottolino"],
        lat: 46.5386,
        lon: 10.1357,
        video_id: "oB0ljXekvgc",
        resort_name: "Livigno Carosello 3000 & Mottolino",
        title_pl: "Livigno — Przegląd tras narciarskich 4K",
        title_en: "Livigno — Carosello 3000 & Mottolino 4K Overview",
    },
];

fn approx_distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let dlat = (lat2 - lat1) * 111.0;
    let avg_lat_rad = ((lat1 + lat2) * 0.5).to_radians();
    let dlon = (lon2 - lon1) * 111.0 * avg_lat_rad.cos();
    (dlat * dlat + dlon * dlon).sqrt()
}

fn resolve_ski_resort_video(
    report: &WeatherReport,
    explicit_youtube: Option<&str>,
    language: Language,
) -> Option<Value> {
    if let Some(id) = explicit_youtube.and_then(extract_youtube_id) {
        let prefix = language.pick("Wideo ze stoku", "Slope video");
        return Some(json!({
            "videoId": id,
            "resortName": report.location.name,
            "title": format!("{prefix} · {}", report.location.name),
            "badgeLabel": language.pick("YouTube · Wideo", "YouTube · Video"),
        }));
    }

    let badge = language.pick("Ośrodek narciarski · YouTube", "Ski resort · YouTube");
    let city_slug = slugify(&report.location.name);
    if let Some(preset) = SKI_RESORT_PRESETS.iter().find(|preset| {
        preset.slugs.iter().any(|s| city_slug.contains(s))
            && approx_distance_km(
                report.location.latitude,
                report.location.longitude,
                preset.lat,
                preset.lon,
            ) <= 80.0
    }) {
        return Some(json!({
            "videoId": preset.video_id,
            "resortName": preset.resort_name,
            "title": language.pick(preset.title_pl, preset.title_en),
            "badgeLabel": badge,
        }));
    }

    let nearest = SKI_RESORT_PRESETS
        .iter()
        .map(|preset| {
            let dist = approx_distance_km(
                report.location.latitude,
                report.location.longitude,
                preset.lat,
                preset.lon,
            );
            (dist, preset)
        })
        .filter(|(dist, _)| *dist <= 22.0)
        .min_by(|(a, _), (b, _)| a.total_cmp(b));

    if let Some((_, preset)) = nearest {
        return Some(json!({
            "videoId": preset.video_id,
            "resortName": preset.resort_name,
            "title": language.pick(preset.title_pl, preset.title_en),
            "badgeLabel": badge,
        }));
    }

    None
}

fn evaluate_activity_advice(
    report: &WeatherReport,
    activity: ActivityKind,
    hours_limit: u32,
    language: Language,
) -> Value {
    let temp = num(&report.current, "temperature_2m").unwrap_or(10.0);
    let wind = num(&report.current, "wind_speed_10m").unwrap_or(0.0);
    let precip = num(&report.current, "precipitation").unwrap_or(0.0);
    let aqi = num(&report.air_quality, "european_aqi");

    if activity.is_winter_sport() {
        let snow_depth_cm = num(&report.current, "snow_depth")
            .or_else(|| first_hourly_num(report, "snow_depth"))
            .unwrap_or(0.0)
            * 100.0;
        let snowfall_24h_cm = sum_hourly_num(report, "snowfall", 24)
            .max(num(&report.current, "snowfall").unwrap_or(0.0));
        let wind_gusts = num(&report.current, "wind_gusts_10m")
            .or_else(|| first_hourly_num(report, "wind_gusts_10m"))
            .unwrap_or(wind);
        let visibility_km = first_hourly_num(report, "visibility").map(|v| v / 1000.0);

        let (verdict, tail) =
            if wind_gusts > 65.0 || (snow_depth_cm < 3.0 && snowfall_24h_cm < 1.0 && temp > 4.0) {
                (
                    "avoid",
                    language.pick("trudne warunki zimowe", "poor winter conditions"),
                )
            } else if wind_gusts > 45.0
                || snow_depth_cm < 15.0
                || visibility_km.is_some_and(|v| v < 1.5)
            {
                (
                    "caution",
                    language.pick(
                        "warunki wymagają ostrożności",
                        "conditions call for caution",
                    ),
                )
            } else {
                (
                    "recommended",
                    language.pick("świetne warunki na stok", "great slope conditions"),
                )
            };

        let headline = format!("{}: {}", activity.display(language), tail);
        let summary = match language {
            Language::Pl => format!(
                "{}: {:.1}°C, pokrywa śnieżna {:.0} cm (świeży opad 24h: +{:.1} cm), porywy wiatru {:.0} km/h.",
                report.location.name, temp, snow_depth_cm, snowfall_24h_cm, wind_gusts
            ),
            Language::En => format!(
                "{}: {:.1}°C, snow base {:.0} cm (24h fresh snowfall: +{:.1} cm), wind gusts {:.0} km/h.",
                report.location.name, temp, snow_depth_cm, snowfall_24h_cm, wind_gusts
            ),
        };

        return json!({
            "verdict": verdict,
            "headline": headline,
            "summary": summary,
        });
    }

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

    let icy_risk = temp <= 1.0 && (precip > 0.0 || sum_hourly_num(report, "snowfall", 6) > 0.2);

    let (verdict, tail) = if aqi.is_some_and(|v| v > 60.0) || wind > 45.0 || precip > 3.0 {
        (
            "avoid",
            language.pick("lepiej przełożyć trening", "better postpone your workout"),
        )
    } else if aqi.is_some_and(|v| v > 40.0)
        || max_precip_prob >= 60.0
        || wind > 28.0
        || temp < -5.0
        || icy_risk
    {
        (
            "caution",
            language.pick(
                "warunki wymagają ostrożności",
                "conditions call for caution",
            ),
        )
    } else {
        (
            "recommended",
            language.pick("dobre warunki na wyjście", "good conditions to head out"),
        )
    };
    let headline = format!("{}: {}", activity.display(language), tail);

    let aqi_part = match aqi {
        Some(v) => format!("EU AQI {}", v.round() as i64),
        None => language.pick("brak danych AQI", "no AQI data").to_string(),
    };
    let ice_note = if icy_risk {
        language.pick(
            " Uwaga: możliwe oblodzenie nawierzchni.",
            " Note: possible icy surfaces.",
        )
    } else {
        ""
    };

    let summary = match language {
        Language::Pl => format!(
            "{}: {:.1}°C, wiatr {:.0} km/h, {}, maks. szansa opadów w ciągu {}h: {:.0}%.{}",
            report.location.name, temp, wind, aqi_part, hours_limit, max_precip_prob, ice_note
        ),
        Language::En => format!(
            "{}: {:.1}°C, wind {:.0} km/h, {}, max. chance of precipitation within {}h: {:.0}%.{}",
            report.location.name, temp, wind, aqi_part, hours_limit, max_precip_prob, ice_note
        ),
    };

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
        "language": { "@path": "/prefs/language" },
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
            "longitude": { "@path": format!("{base_path}/location/longitude") },
            "language": { "@path": "/prefs/language" }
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

fn build_snow_card_component(id: &str, base_path: &str) -> Value {
    json!({
        "id": id,
        "component": "SnowConditionsCard",
        "language": { "@path": "/prefs/language" },
        "locationName": { "@path": format!("{base_path}/locationName") },
        "snowDepthCm": { "@path": format!("{base_path}/snowDepthCm") },
        "snowfall24hCm": { "@path": format!("{base_path}/snowfall24hCm") },
        "snowfall7dCm": { "@path": format!("{base_path}/snowfall7dCm") },
        "freezingLevelM": { "@path": format!("{base_path}/freezingLevelM") },
        "elevationM": { "@path": format!("{base_path}/elevationM") },
        "windGustsKmh": { "@path": format!("{base_path}/windGustsKmh") },
        "visibilityKm": { "@path": format!("{base_path}/visibilityKm") },
        "slopeRating": { "@path": format!("{base_path}/slopeRating") },
        "slopeTone": { "@path": format!("{base_path}/slopeTone") },
        "liftStatus": { "@path": format!("{base_path}/liftStatus") },
        "liftTone": { "@path": format!("{base_path}/liftTone") },
    })
}

fn build_video_card_component(id: &str, base_path: &str) -> Value {
    json!({
        "id": id,
        "component": "SkiResortVideoCard",
        "language": { "@path": "/prefs/language" },
        "videoId": { "@path": format!("{base_path}/videoId") },
        "resortName": { "@path": format!("{base_path}/resortName") },
        "title": { "@path": format!("{base_path}/title") },
        "badgeLabel": { "@path": format!("{base_path}/badgeLabel") },
    })
}

/// Composes an A2UI 1.0 surface tailored to the user's intent for a single location.
pub fn compose_single_city_a2ui(
    report: &WeatherReport,
    intent: WeatherIntent,
    activity: ActivityKind,
    hours_limit: Option<u32>,
    language: Language,
) -> Vec<Value> {
    compose_single_city_a2ui_with_video(report, intent, activity, hours_limit, language, None)
}

/// Like [`compose_single_city_a2ui`], with an optional explicit YouTube URL or 11-char video ID.
pub fn compose_single_city_a2ui_with_video(
    report: &WeatherReport,
    intent: WeatherIntent,
    activity: ActivityKind,
    hours_limit: Option<u32>,
    language: Language,
    explicit_youtube: Option<&str>,
) -> Vec<Value> {
    let aqi_data = build_aqi_data(report, language);
    let snow_data = build_snow_data(report, activity.is_winter_sport(), language);
    let video_data = resolve_ski_resort_video(report, explicit_youtube, language);
    let effective_hours = hours_limit
        .unwrap_or(match intent {
            WeatherIntent::Activity if activity.is_winter_sport() => 12,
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
                "activity": format!("{} · {}", activity.display(language), report.location.name),
                "verdict": { "@path": "/advice/verdict" },
                "headline": { "@path": "/advice/headline" },
                "summary": { "@path": "/advice/summary" },
                "unit": { "@path": "/prefs/unit" },
                "language": { "@path": "/prefs/language" },
                "primaryActionLabel": language.pick("Odśwież dane", "Refresh data"),
                "primaryAction": {
                    "functionCall": {
                        "@call": "refreshWeather",
                        "args": {
                            "name": { "@path": "/location/name" },
                            "latitude": { "@path": "/location/latitude" },
                            "longitude": { "@path": "/location/longitude" },
                            "activity": { "@path": "/prefs/activity" },
                            "hoursLimit": { "@path": "/prefs/hoursLimit" },
                            "language": { "@path": "/prefs/language" }
                        }
                    }
                },
                "secondaryActionLabel": language.pick("Przełącz °C / °F", "Toggle °C / °F"),
                "secondaryAction": {
                    "functionCall": {
                        "@call": "switchUnit",
                        "args": { "currentUnit": { "@path": "/prefs/unit" } }
                    }
                }
            }));

            if snow_data.is_some() {
                children.push("snow_conditions".to_string());
                components.push(build_snow_card_component("snow_conditions", "/snow"));
            }

            if video_data.is_some() {
                children.push("ski_video".to_string());
                components.push(build_video_card_component("ski_video", "/video"));
            }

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
                    "adviceText": { "@path": "/airQuality/advice" },
                    "language": { "@path": "/prefs/language" }
                }));
            }

            children.push("hourly_chart".to_string());
            components.push(json!({
                "id": "hourly_chart",
                "component": "HourlyForecastChart",
                "title": if activity.is_winter_sport() {
                    language.pick("Warunki godzinowe na stoku", "Hourly slope forecast")
                } else {
                    language.pick("Okno pogodowe na trening", "Workout weather window")
                },
                "hoursLimit": { "@path": "/prefs/hoursLimit" },
                "unit": { "@path": "/prefs/unit" },
                "language": { "@path": "/prefs/language" },
                "series": { "@path": "/hourly" },
                "allowRangeSwitch": true,
                "onRangeChange": {
                    "functionCall": {
                        "@call": "setForecastHours",
                        "args": {
                            "hoursLimit": { "@path": "/prefs/hoursLimit" },
                            "language": { "@path": "/prefs/language" }
                        }
                    }
                }
            }));
        }
        WeatherIntent::Standard | WeatherIntent::Compare => {
            children.push("current_card".to_string());
            components.push(build_current_card_component("current_card", "", true));

            if snow_data.is_some() {
                children.push("snow_conditions".to_string());
                components.push(build_snow_card_component("snow_conditions", "/snow"));
            }

            if video_data.is_some() && (snow_data.is_some() || explicit_youtube.is_some()) {
                children.push("ski_video".to_string());
                components.push(build_video_card_component("ski_video", "/video"));
            }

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
                    "adviceText": { "@path": "/airQuality/advice" },
                    "language": { "@path": "/prefs/language" }
                }));
            }

            children.push("hourly_chart".to_string());
            components.push(json!({
                "id": "hourly_chart",
                "component": "HourlyForecastChart",
                "title": language.pick("Prognoza godzinowa", "Hourly forecast"),
                "hoursLimit": { "@path": "/prefs/hoursLimit" },
                "unit": { "@path": "/prefs/unit" },
                "language": { "@path": "/prefs/language" },
                "series": { "@path": "/hourly" },
                "allowRangeSwitch": true,
                "onRangeChange": {
                    "functionCall": {
                        "@call": "setForecastHours",
                        "args": {
                            "hoursLimit": { "@path": "/prefs/hoursLimit" },
                            "language": { "@path": "/prefs/language" }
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

    let advice = evaluate_activity_advice(report, activity, effective_hours, language);

    let data_model = json!({
        "prefs": {
            "unit": "C",
            "hoursLimit": effective_hours,
            "activity": activity.as_context_str(),
            "language": language.code(),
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
        "snow": snow_data.unwrap_or(Value::Null),
        "video": video_data.unwrap_or(Value::Null),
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
    let snow_depth_cm = (num(&report.current, "snow_depth")
        .or_else(|| first_hourly_num(report, "snow_depth"))
        .unwrap_or(0.0)
        * 100.0)
        .max(0.0);
    let snowfall_sum_cm: f64 = indices
        .iter()
        .filter_map(|&i| daily.get("snowfall_sum")?.get(i)?.as_f64())
        .sum();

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
        "snowDepthCm": (snow_depth_cm * 10.0).round() / 10.0,
        "snowfallSumCm": (snowfall_sum_cm * 10.0).round() / 10.0,
        "windMaxKmh": wind_max_kmh,
        "europeanAqi": european_aqi,
    })
}

/// Composes an A2UI 1.0 multi-city comparison surface with table + per-city cards.
pub fn compose_comparison_a2ui(
    reports: &[WeatherReport],
    timeframe: TimeframeKind,
    language: Language,
) -> Vec<Value> {
    compose_comparison_a2ui_with_video(reports, timeframe, language, None)
}

/// Like [`compose_comparison_a2ui`], with an optional explicit YouTube URL or 11-char video ID.
pub fn compose_comparison_a2ui_with_video(
    reports: &[WeatherReport],
    timeframe: TimeframeKind,
    language: Language,
    explicit_youtube: Option<&str>,
) -> Vec<Value> {
    let rows: Vec<Value> = reports
        .iter()
        .map(|r| build_comparison_row(r, timeframe))
        .collect();
    let city_nodes: Vec<Value> = reports.iter().map(build_city_data_node).collect();
    let any_snow = reports
        .iter()
        .any(|r| build_snow_data(r, false, language).is_some());
    let any_video = explicit_youtube.is_some()
        || reports
            .iter()
            .any(|r| resolve_ski_resort_video(r, None, language).is_some());

    let mut children = vec!["comparison_table".to_string()];
    let mut components = vec![json!({
        "id": "comparison_table",
        "component": "MultiCityComparisonTable",
        "title": timeframe.label(language),
        "timeframeLabel": reports
            .iter()
            .map(|r| r.location.name.as_str())
            .collect::<Vec<_>>()
            .join(" · "),
        "unit": { "@path": "/prefs/unit" },
        "language": { "@path": "/prefs/language" },
        "rows": { "@path": "/comparisonRows" },
        "selectedCityId": { "@path": "/prefs/selectedCity" },
        "onSelectCity": {
            "functionCall": {
                "@call": "focusCity",
                "args": {
                    "city": { "@path": "/prefs/selectedCity" },
                    "latitude": { "@path": "/prefs/selectedCityLat" },
                    "longitude": { "@path": "/prefs/selectedCityLon" },
                    "language": { "@path": "/prefs/language" }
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

    if any_snow {
        children.push("focused_snow".to_string());
        components.push(build_snow_card_component("focused_snow", "/focused/snow"));
    }

    if any_video {
        children.push("focused_video".to_string());
        components.push(build_video_card_component(
            "focused_video",
            "/focused/video",
        ));
    }

    children.push("focused_hourly".to_string());
    components.push(json!({
        "id": "focused_hourly",
        "component": "HourlyForecastChart",
        "title": { "@path": "/focused/chartTitle" },
        "hoursLimit": { "@path": "/prefs/hoursLimit" },
        "unit": { "@path": "/prefs/unit" },
        "language": { "@path": "/prefs/language" },
        "series": { "@path": "/focused/hourly" },
        "allowRangeSwitch": true,
        "onRangeChange": {
            "functionCall": {
                "@call": "setForecastHours",
                "args": {
                    "hoursLimit": { "@path": "/prefs/hoursLimit" },
                    "language": { "@path": "/prefs/language" }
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
    let first_snow = first
        .and_then(|r| build_snow_data(r, any_snow, language))
        .unwrap_or_else(|| json!({}));
    let first_video = first
        .and_then(|r| resolve_ski_resort_video(r, explicit_youtube, language))
        .unwrap_or_else(|| json!({ "videoId": "" }));
    let data_model = json!({
        "prefs": {
            "unit": "C",
            "hoursLimit": 12,
            "selectedCity": first.map(|r| r.location.name.as_str()).unwrap_or(""),
            "selectedCityLat": first.map(|r| r.location.latitude).unwrap_or(0.0),
            "selectedCityLon": first.map(|r| r.location.longitude).unwrap_or(0.0),
            "language": language.code(),
        },
        "comparisonRows": rows,
        "cities": city_nodes,
        "focused": {
            "chartTitle": first
                .map(|r| hourly_details_title(&r.location.name, language))
                .unwrap_or_else(|| hourly_details_label(language).to_string()),
            "hourly": first.map(|r| r.hourly.clone()).unwrap_or_else(|| json!({})),
            "snow": first_snow,
            "video": first_video,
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

fn hourly_details_label(language: Language) -> &'static str {
    language.pick("Szczegóły godzinowe", "Hourly details")
}

fn hourly_details_title(city: &str, language: Language) -> String {
    format!("{}: {}", hourly_details_label(language), city)
}

/// Builds `updateDataModel` + `agentFunctionResponse` messages after a `refreshWeather` call.
pub fn build_refresh_delta_messages(
    surface_id: &str,
    function_call_id: &str,
    report: &WeatherReport,
    base_path: Option<&str>,
    activity: ActivityKind,
    hours_limit: u32,
    language: Language,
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

    if let Some(aqi) = build_aqi_data(report, language) {
        messages.push(json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/airQuality",
                "value": aqi,
            }
        }));
    }

    if let Some(snow) = build_snow_data(report, activity.is_winter_sport(), language) {
        messages.push(json!({
            "version": A2UI_VERSION,
            "updateDataModel": {
                "surfaceId": surface_id,
                "path": "/snow",
                "value": snow,
            }
        }));
    }

    messages.push(json!({
        "version": A2UI_VERSION,
        "updateDataModel": {
            "surfaceId": surface_id,
            "path": "/advice",
            "value": evaluate_activity_advice(report, activity, hours_limit.clamp(1, 48), language),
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
    language: Language,
) -> Vec<Value> {
    let snow = build_snow_data(report, true, language).unwrap_or_else(|| json!({}));
    let video = resolve_ski_resort_video(report, None, language)
        .unwrap_or_else(|| json!({ "videoId": "" }));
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
                    "chartTitle": hourly_details_title(&report.location.name, language),
                    "hourly": report.hourly,
                    "snow": snow,
                    "video": video,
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
            elevation: Some(110.0),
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
            Language::Pl,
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
        let msgs = compose_comparison_a2ui(&reports, TimeframeKind::Weekend, Language::Pl);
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
            Language::Pl,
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
            Language::Pl,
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
            Language::Pl,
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

    fn collect_component_strings(components: &[Value], key: &str) -> Vec<String> {
        components
            .iter()
            .filter_map(|c| c[key].as_str().map(str::to_string))
            .collect()
    }

    #[test]
    fn language_defaults_to_polish_and_accepts_locale_aliases() {
        assert_eq!(Language::default(), Language::Pl);
        assert_eq!(Language::from_value(None), Language::Pl);
        assert_eq!(Language::from_value(Some(&json!("en"))), Language::En);
        assert_eq!(Language::from_value(Some(&json!("en-US"))), Language::En);
        assert_eq!(Language::from_value(Some(&json!("pl-PL"))), Language::Pl);
        assert_eq!(Language::from_value(Some(&json!("xx"))), Language::Pl);
        assert_eq!(Language::from_value(Some(&json!(42))), Language::Pl);
        assert_eq!(Language::En.code(), "en");
        assert_eq!(Language::Pl.code(), "pl");
    }

    #[test]
    fn activity_intent_is_fully_polish_by_default() {
        let report = sample_report("Warszawa", Some(19.0));
        let msgs = compose_single_city_a2ui(
            &report,
            WeatherIntent::Activity,
            ActivityKind::Running,
            None,
            Language::Pl,
        );
        let cs = &msgs[0]["createSurface"];
        let components = cs["components"].as_array().unwrap();
        assert_eq!(cs["dataModel"]["prefs"]["language"], "pl");
        assert_eq!(components[1]["activity"], "Bieganie · Warszawa");
        assert_eq!(components[1]["primaryActionLabel"], "Odśwież dane");
        assert_eq!(components[1]["secondaryActionLabel"], "Przełącz °C / °F");
        assert_eq!(components[3]["title"], "Okno pogodowe na trening");
        assert_eq!(
            cs["dataModel"]["advice"]["headline"],
            "Bieganie: dobre warunki na wyjście"
        );
        assert!(
            cs["dataModel"]["advice"]["summary"]
                .as_str()
                .unwrap()
                .contains("wiatr")
        );
        assert_eq!(cs["dataModel"]["airQuality"]["rating"], "Dobra");
    }

    #[test]
    fn activity_intent_renders_english_text_and_binds_language_everywhere() {
        let report = sample_report("London", Some(19.0));
        let msgs = compose_single_city_a2ui(
            &report,
            WeatherIntent::Activity,
            ActivityKind::Running,
            None,
            Language::En,
        );
        let cs = &msgs[0]["createSurface"];
        let components = cs["components"].as_array().unwrap();
        let model = &cs["dataModel"];

        assert_eq!(model["prefs"]["language"], "en");
        assert_eq!(components[1]["activity"], "Running · London");
        assert_eq!(components[1]["primaryActionLabel"], "Refresh data");
        assert_eq!(components[1]["secondaryActionLabel"], "Toggle °C / °F");
        assert_eq!(
            components[1]["primaryAction"]["functionCall"]["args"]["language"]["@path"],
            "/prefs/language"
        );
        assert_eq!(components[3]["title"], "Workout weather window");
        assert_eq!(
            model["advice"]["headline"],
            "Running: good conditions to head out"
        );
        let summary = model["advice"]["summary"].as_str().unwrap();
        assert!(summary.starts_with("London: 15.0°C, wind 10 km/h, EU AQI 19"));
        assert_eq!(model["airQuality"]["rating"], "Good");
        assert_eq!(
            model["airQuality"]["advice"],
            "Clean air — no restrictions on outdoor activity."
        );

        // Every weather-catalog component must receive the language binding.
        for c in components.iter().skip(1) {
            assert_eq!(c["language"]["@path"], "/prefs/language", "{c}");
        }

        // No Polish leftovers in server-composed text.
        let all_text = serde_json::to_string(&msgs).unwrap();
        for polish in [
            "Bieganie",
            "Odśwież",
            "Przełącz",
            "wiatr",
            "Dobra",
            "trening",
        ] {
            assert!(!all_text.contains(polish), "found Polish `{polish}`");
        }
    }

    #[test]
    fn standard_intent_uses_english_chart_title() {
        let report = sample_report("London", None);
        let msgs = compose_single_city_a2ui(
            &report,
            WeatherIntent::Standard,
            ActivityKind::Running,
            None,
            Language::En,
        );
        let components = msgs[0]["createSurface"]["components"].as_array().unwrap();
        assert_eq!(
            collect_component_strings(components, "title"),
            vec!["Hourly forecast"]
        );
        assert_eq!(
            components[1]["onRefresh"]["functionCall"]["args"]["language"]["@path"],
            "/prefs/language"
        );
    }

    #[test]
    fn compare_intent_localizes_title_and_focus_chart() {
        let reports = vec![
            sample_report("London", Some(16.0)),
            sample_report("Paris", Some(42.0)),
        ];
        let en = compose_comparison_a2ui(&reports, TimeframeKind::Weekend, Language::En);
        let cs = &en[0]["createSurface"];
        assert_eq!(cs["components"][1]["title"], "Weekend comparison");
        assert_eq!(cs["dataModel"]["prefs"]["language"], "en");
        assert_eq!(
            cs["dataModel"]["focused"]["chartTitle"],
            "Hourly details: London"
        );
        assert_eq!(
            cs["components"][1]["onSelectCity"]["functionCall"]["args"]["language"]["@path"],
            "/prefs/language"
        );

        let pl = compose_comparison_a2ui(&reports, TimeframeKind::Now, Language::Pl);
        let cs = &pl[0]["createSurface"];
        assert_eq!(cs["components"][1]["title"], "Warunki bieżące");
        assert_eq!(
            cs["dataModel"]["focused"]["chartTitle"],
            "Szczegóły godzinowe: London"
        );
    }

    #[test]
    fn refresh_and_focus_deltas_respect_language() {
        let report = sample_report("London", Some(50.0));
        let refresh = build_refresh_delta_messages(
            "activity-london",
            "call-r",
            &report,
            None,
            ActivityKind::Walking,
            3,
            Language::En,
        );
        let advice = refresh
            .iter()
            .find(|m| m["updateDataModel"]["path"] == "/advice")
            .unwrap();
        assert_eq!(
            advice["updateDataModel"]["value"]["headline"],
            "Walking: conditions call for caution"
        );
        let aqi = refresh
            .iter()
            .find(|m| m["updateDataModel"]["path"] == "/airQuality")
            .unwrap();
        assert_eq!(aqi["updateDataModel"]["value"]["rating"], "Moderate");

        let focus_en = build_focus_city_delta_messages(
            "multi-city-comparison",
            "call-f",
            &report,
            Language::En,
        );
        assert_eq!(
            focus_en[1]["updateDataModel"]["value"]["chartTitle"],
            "Hourly details: London"
        );
        let focus_pl = build_focus_city_delta_messages(
            "multi-city-comparison",
            "call-f",
            &report,
            Language::Pl,
        );
        assert_eq!(
            focus_pl[1]["updateDataModel"]["value"]["chartTitle"],
            "Szczegóły godzinowe: London"
        );
    }

    #[test]
    fn skiing_activity_renders_localized_snow_conditions_and_youtube_video() {
        let mut report = sample_report("Zakopane", Some(18.0));
        report.location.latitude = 49.2992;
        report.location.longitude = 19.9496;
        report.elevation = Some(1987.0);
        report.current["temperature_2m"] = json!(-6.4);
        report.current["snow_depth"] = json!(0.65);
        report.current["snowfall"] = json!(2.0);
        report.current["wind_gusts_10m"] = json!(28.0);
        report.hourly["snowfall"] = json!([4.0, 3.5, 2.5]);
        report.hourly["freezing_level_height"] = json!([1150.0, 1120.0, 1100.0]);
        report.hourly["visibility"] = json!([15000.0, 12000.0, 12000.0]);

        let pl = compose_single_city_a2ui(
            &report,
            WeatherIntent::Activity,
            ActivityKind::Skiing,
            None,
            Language::Pl,
        );
        let cs_pl = &pl[0]["createSurface"];
        let types: Vec<&str> = cs_pl["components"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["component"].as_str())
            .collect();
        assert_eq!(
            types,
            vec![
                "Column",
                "ActivityRecommendationBanner",
                "SnowConditionsCard",
                "SkiResortVideoCard",
                "AirQualityGauge",
                "HourlyForecastChart"
            ]
        );
        assert_eq!(cs_pl["dataModel"]["snow"]["snowDepthCm"], json!(65.0));
        assert_eq!(cs_pl["dataModel"]["video"]["videoId"], json!("JcggkAPPwhc"));
        assert_eq!(
            cs_pl["dataModel"]["advice"]["verdict"],
            json!("recommended")
        );
        assert_eq!(
            cs_pl["dataModel"]["snow"]["slopeRating"],
            json!("Świetna baza śnieżna")
        );

        let en = compose_single_city_a2ui(
            &report,
            WeatherIntent::Activity,
            ActivityKind::Skiing,
            None,
            Language::En,
        );
        let cs_en = &en[0]["createSurface"];
        for c in cs_en["components"].as_array().unwrap().iter().skip(1) {
            assert_eq!(c["language"]["@path"], "/prefs/language", "{c}");
        }
        assert_eq!(
            cs_en["dataModel"]["advice"]["headline"],
            json!("Skiing / Snowboarding: great slope conditions")
        );
        assert_eq!(
            cs_en["dataModel"]["snow"]["slopeRating"],
            json!("Excellent snow base")
        );
        assert_eq!(
            cs_en["dataModel"]["video"]["title"],
            json!("Kasprowy Wierch — Gąsienicowa & Goryczkowa Slopes")
        );
    }

    #[test]
    fn extract_youtube_id_supports_watch_short_live_and_raw_ids() {
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/watch?v=eUosdXtIAww&t=10s").as_deref(),
            Some("eUosdXtIAww")
        );
        assert_eq!(
            extract_youtube_id("https://youtu.be/JcggkAPPwhc?si=abc").as_deref(),
            Some("JcggkAPPwhc")
        );
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/live/FN7r6WsEm1g").as_deref(),
            Some("FN7r6WsEm1g")
        );
        assert_eq!(
            extract_youtube_id("VZ-nf7LUMVQ").as_deref(),
            Some("VZ-nf7LUMVQ")
        );
        assert_eq!(extract_youtube_id("https://evil.example/xss"), None);
    }
}
