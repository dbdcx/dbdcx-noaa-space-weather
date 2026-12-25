<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>NOAA: Space Weather</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The planetary K index of geomagnetic activity,
observed and forecast, and the alerts of the Space Weather Prediction Center of NOAA. [More](docs/noaa-space-
weather.md).

```sql
SELECT * FROM swpc_kp_index() LIMIT 10
```

```sh
bazel build //:noaa-space-weather   # bazel-bin/noaa-space-weather.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
