//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::{PAGE_SIZE, Source};
use crate::value::{Column, Type};

/// Climate TRACE emissions by source
pub struct Sources;

impl Source for Sources {
    const COLUMNS: &'static [Column] = &[
        ("id", Type::BigInt),
        ("name", Type::Varchar),
        ("sector", Type::Varchar),
        ("subsector", Type::Varchar),
        ("country", Type::Varchar),
        ("assetType", Type::Varchar),
        ("sourceType", Type::Varchar),
        ("longitude", Type::Double),
        ("latitude", Type::Double),
        ("gas", Type::Varchar),
        ("emissionsQuantity", Type::Double),
        ("emissionsFactor", Type::Double),
        ("emissionsFactorUnits", Type::Varchar),
        ("activity", Type::Double),
        ("activityUnits", Type::Varchar),
        ("capacity", Type::Double),
        ("capacityUnits", Type::Varchar),
        ("capacityFactor", Type::Double),
        ("year", Type::BigInt),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(Url::new("https://api.climatetrace.org/v7/sources")
            .with("subsectors", call.string_argument(0)?)
            .with("year", call.integer_argument(1)?)
            .with_optional("gadmId", call.optional_string_argument(2)?)
            .with(
                "gas",
                one_of(
                    "gas",
                    call.optional_string_argument(3)?,
                    &["co2e_100yr", "co2e_20yr", "co2", "ch4", "n2o"],
                )?
                .unwrap_or_else(|| "co2e_100yr".into()),
            )
            .with("limit", PAGE_SIZE))
    }
}

/// The value if it is one of these. The source would ignore others or answer an error that does not name them.
fn one_of(name: &str, value: Option<String>, values: &[&str]) -> Result<Option<String>, Error> {
    match value {
        Some(value) if !values.contains(&value.as_str()) => Err(Error::new(format!(
            "{name} must be one of {}, not '{value}'",
            values.join(", ")
        ))),
        value => Ok(value),
    }
}
