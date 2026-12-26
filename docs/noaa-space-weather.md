# noaa-space-weather

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The planetary K index of geomagnetic activity, observed and forecast, and the alerts of the Space Weather Prediction Center of NOAA.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`swpc_kp_index`](#swpc_kp_index) | Planetary K index, last 7 days |
| [`swpc_kp_forecast`](#swpc_kp_forecast) | Planetary K index: observed and 3-day forecast |
| [`swpc_alerts`](#swpc_alerts) | Space weather alerts, watches and warnings |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://services.swpc.noaa.gov`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### swpc_kp_index

`swpc_kp_index()`: Planetary K index, last 7 days.

```sql
SELECT * FROM swpc_kp_index() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `time_tag` | timestamp with time zone | Start of the 3-hour period, UTC. |
| `Kp` | double | Planetary K index, 0 (quiet) to 9 (extreme storm). 5 and above is a geomagnetic storm (G1 to G5 on NOAA's scale). |
| `a_running` | bigint | Running A index: the linear equivalent of the K indices of the last 24 hours. |
| `station_count` | bigint | Number of observatories behind the value. |

### swpc_kp_forecast

`swpc_kp_forecast()`: Planetary K index: observed and 3-day forecast.

```sql
SELECT * FROM swpc_kp_forecast() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `time_tag` | timestamp with time zone | Start of the 3-hour period, UTC. |
| `kp` | double | Planetary K index, 0 to 9. |
| `observed` | varchar | observed, estimated or predicted. |
| `noaa_scale` | varchar | NOAA geomagnetic storm level, G1 (minor) to G5 (extreme); NULL below storm level. |

### swpc_alerts

`swpc_alerts()`: Space weather alerts, watches and warnings.

```sql
SELECT * FROM swpc_alerts() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `product_id` | varchar | Code of the product, e.g. K04A (K index of 4, alert). |
| `issue_datetime` | timestamp with time zone | When it was issued, UTC. |
| `message` | varchar | Full text of the message. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request returns all records.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:noaa-space-weather` builds `bazel-bin/noaa-space-weather.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [swpc](https://www.swpc.noaa.gov/) | Public Domain (U.S. Government work) | NOAA Space Weather Prediction Center |
