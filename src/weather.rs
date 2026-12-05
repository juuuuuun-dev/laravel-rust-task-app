use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

const TOKYO_LATITUDE: f64 = 35.6895;
const TOKYO_LONGITUDE: f64 = 139.6917;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Weather {
    pub temperature: f64,
    pub high: f64,
    pub low: f64,
    pub description: String,
    pub icon: String,
}

#[derive(Deserialize)]
struct Forecast {
    current: CurrentBlock,
    daily: DailyBlock,
}

#[derive(Deserialize)]
struct CurrentBlock {
    temperature_2m: f64,
    weather_code: u8,
}

#[derive(Deserialize)]
struct DailyBlock {
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
}

/// Today's Tokyo weather, cached for 30 minutes. Returns `None` instead of
/// an error so a slow or unreachable weather API never breaks a page that
/// merely displays it alongside other content.
pub async fn tokyo() -> Option<Weather> {
    cache::remember("weather:tokyo", 30.minutes(), async || fetch_tokyo().await)
        .await
        .ok()
}

async fn fetch_tokyo() -> laravel::Result<Weather> {
    let forecast: Forecast = client::get("https://api.open-meteo.com/v1/forecast")
        .query(json!({
            "latitude": TOKYO_LATITUDE,
            "longitude": TOKYO_LONGITUDE,
            "current": "temperature_2m,weather_code",
            "daily": "temperature_2m_max,temperature_2m_min",
            "timezone": "Asia/Tokyo",
            "forecast_days": 1,
        }))
        .ensure_successful()
        .await?
        .json()?;

    let (description, icon) = describe(forecast.current.weather_code);

    Ok(Weather {
        temperature: forecast.current.temperature_2m,
        high: forecast.daily.temperature_2m_max[0],
        low: forecast.daily.temperature_2m_min[0],
        description: description.to_string(),
        icon: icon.to_string(),
    })
}

/// Maps a WMO weather code (https://open-meteo.com/en/docs) to a short
/// description and emoji.
fn describe(code: u8) -> (&'static str, &'static str) {
    match code {
        0 => ("Clear sky", "☀️"),
        1 | 2 => ("Partly cloudy", "⛅"),
        3 => ("Overcast", "☁️"),
        45 | 48 => ("Fog", "🌫️"),
        51..=57 => ("Drizzle", "🌦️"),
        61..=67 => ("Rain", "🌧️"),
        71..=77 => ("Snow", "❄️"),
        80..=82 => ("Rain showers", "🌧️"),
        85 | 86 => ("Snow showers", "🌨️"),
        95..=99 => ("Thunderstorm", "⛈️"),
        _ => ("Unknown", "🌡️"),
    }
}
