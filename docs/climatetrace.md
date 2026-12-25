# climatetrace

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The yearly emissions of power plants, refineries, mines, factories and other sources worldwide, estimated by Climate TRACE.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`climatetrace_sources`](#climatetrace_sources) | Climate TRACE emissions by source |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://api.climatetrace.org`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### climatetrace_sources

`climatetrace_sources(subsector, year, country => …, gas => …)`: Climate TRACE emissions by source.

```sql
SELECT * FROM climatetrace_sources('oil-and-gas-refining', 2024, country => 'USA') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `subsector` | varchar | required | kind of source, e.g. electricity-generation, oil-and-gas-refining, oil-and-gas-production, coal-mining, cement, iron-and-steel (the full list: https://api.climatetrace.org/v6/definitions/subsectors) |
| `year` | bigint | required | year of the emissions, e.g. 2024 |
| `country` | varchar |  | ISO 3166 alpha-3 country code, or a GADM id for a smaller area, e.g. USA or IND.12_1 |
| `gas` | varchar | co2e_100yr | gas; co2e_* is all gases as CO2 equivalent over 100 or 20 years; one of co2e_100yr, co2e_20yr, co2, ch4, n2o |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Climate TRACE id of the source. |
| `name` | varchar | Name of the source. |
| `sector` | varchar | Sector, e.g. power. |
| `subsector` | varchar | Subsector, e.g. electricity-generation. |
| `country` | varchar | ISO 3166 alpha-3 country code. |
| `assetType` | varchar | Type within the subsector, e.g. the fuels of a power plant. |
| `sourceType` | varchar | point-source for a single facility, or the kind of area the emissions are summed over. |
| `longitude` | double | Longitude of the source's centre, decimal degrees (EPSG:4326). |
| `latitude` | double | Latitude of the source's centre, decimal degrees (EPSG:4326). |
| `gas` | varchar | Gas the emissions are of. |
| `emissionsQuantity` | double | Modelled emissions in the year, tonnes of the gas. |
| `emissionsFactor` | double | Emissions per unit of activity. |
| `emissionsFactorUnits` | varchar | Unit of the emissions factor. |
| `activity` | double | Activity in the year, e.g. electricity generated. |
| `activityUnits` | varchar | Unit of the activity, e.g. MWh. |
| `capacity` | double | Capacity of the source. |
| `capacityUnits` | varchar | Unit of the capacity, e.g. MW. |
| `capacityFactor` | double | Activity relative to capacity, as Climate TRACE reports it. |
| `year` | bigint | Year of the emissions. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks for pages, first for one, then for 2 and 4 at a time, until a page is not full.
Records are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:climatetrace` builds `bazel-bin/climatetrace.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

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
| [climatetrace](https://climatetrace.org/) | CC BY 4.0 | Climate TRACE |
