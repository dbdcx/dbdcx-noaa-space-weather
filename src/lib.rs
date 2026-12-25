//! NOAA: Space Weather. sources.rs has what the functions ask for and their columns, and json.rs their implementation.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod http;
mod json;
mod sources;
mod value;

use json::Read;

dbdcx::export! {
    table "swpc_kp_index" => Read<sources::KpIndex>,
    table "swpc_kp_forecast" => Read<sources::KpForecast>,
    table "swpc_alerts" => Read<sources::Alerts>,
}
