//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::Source;
use crate::value::{Column, Type};

/// Planetary K index, last 7 days
pub struct KpIndex;

impl Source for KpIndex {
    const COLUMNS: &'static [Column] = &[
        ("time_tag", Type::Timestamp),
        ("Kp", Type::Double),
        ("a_running", Type::BigInt),
        ("station_count", Type::BigInt),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(Url::new(
            "https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json",
        ))
    }
}

/// Planetary K index: observed and 3-day forecast
pub struct KpForecast;

impl Source for KpForecast {
    const COLUMNS: &'static [Column] = &[
        ("time_tag", Type::Timestamp),
        ("kp", Type::Double),
        ("observed", Type::Varchar),
        ("noaa_scale", Type::Varchar),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(Url::new(
            "https://services.swpc.noaa.gov/products/noaa-planetary-k-index-forecast.json",
        ))
    }
}

/// Space weather alerts, watches and warnings
pub struct Alerts;

impl Source for Alerts {
    const COLUMNS: &'static [Column] = &[
        ("product_id", Type::Varchar),
        ("issue_datetime", Type::Timestamp),
        ("message", Type::Varchar),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(Url::new("https://services.swpc.noaa.gov/products/alerts.json"))
    }
}
