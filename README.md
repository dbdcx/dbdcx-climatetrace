<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>Climate TRACE Emissions</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The yearly emissions of power plants, refineries,
mines, factories and other sources worldwide, estimated by Climate TRACE. [More](docs/climatetrace.md).

```sql
SELECT * FROM climatetrace_sources('oil-and-gas-refining', 2024, country => 'USA') LIMIT 10
```

```sh
bazel build //:climatetrace   # bazel-bin/climatetrace.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
