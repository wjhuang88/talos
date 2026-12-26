//! Original browser argument admission shared by provider and host boundaries.

use std::{collections::BTreeMap, fmt};

use serde::{
    Deserialize,
    de::{MapAccess, Visitor},
};
use serde_json::{Value, value::RawValue};

/// Bounded original JSON parsed before duplicate keys can be lost.
///
/// This is syntax evidence only, never permission or semantic admission. Trusted
/// transports must supply original argument bytes, not reserialized `Value`.
/// There is deliberately no Deserialize or Value constructor for this type.
pub struct BrowserRawArguments {
    fields: BTreeMap<String, Value>,
    integers: BTreeMap<String, u64>,
}

impl fmt::Debug for BrowserRawArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BrowserRawArguments { .. }")
    }
}

/// Content-free raw browser argument failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BrowserRawArgumentsError {
    /// Original argument bytes exceed the v2 request budget.
    #[error("browser request exceeds 16 KiB")]
    TooLarge,
    /// Invalid JSON, duplicate keys, non-object input or non-scalar fields.
    #[error("invalid browser argument JSON")]
    Invalid,
}

impl BrowserRawArguments {
    /// Checks original argument JSON, including escaped duplicate field names.
    /// Call only at trusted raw ingress; constructing this from reserialized JSON
    /// does not establish the integrity of the original transport.
    pub fn parse_original(raw: &str) -> Result<Self, BrowserRawArgumentsError> {
        if raw.len() > 16 * 1024 {
            return Err(BrowserRawArgumentsError::TooLarge);
        }
        let mut parser = serde_json::Deserializer::from_str(raw);
        let Fields(arguments) =
            Fields::deserialize(&mut parser).map_err(|_| BrowserRawArgumentsError::Invalid)?;
        parser
            .end()
            .map_err(|_| BrowserRawArgumentsError::Invalid)?;
        Ok(arguments)
    }

    /// Returns the unsigned integer represented exactly by the original JSON number,
    /// including decimal and exponent forms. Never rounds a fractional input.
    pub fn exact_u64(&self, field: &str) -> Option<u64> {
        self.integers.get(field).copied()
    }

    /// Returns immutable fields for semantic admission. Check integer fields with
    /// [Self::exact_u64] because a JSON Value can round numbers. May contain secrets;
    /// never send this value to display, logs, or durable replay.
    pub fn fields(&self) -> &BTreeMap<String, Value> {
        &self.fields
    }
}

// The JSON parser has already checked the grammar and the 16 KiB limit.
// Strip insignificant zeros before parsing, so a long mantissa can still
// represent a small integer. A negative remaining scale is fractional.
fn exact_integer(token: &str) -> Option<u64> {
    let (mantissa, exponent) = token.split_once(['e', 'E']).unwrap_or((token, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = [whole, fraction].concat();
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() || significant == "-" {
        return Some(0);
    }
    let scale = exponent
        .parse::<i32>()
        .ok()?
        .checked_sub(i32::try_from(fraction.len()).ok()?)?
        .checked_add(i32::try_from(digits.len() - significant.len()).ok()?)?;
    let multiplier = 10u64.checked_pow(u32::try_from(scale).ok()?)?;
    significant.parse::<u64>().ok()?.checked_mul(multiplier)
}

struct Fields(BrowserRawArguments);

impl<'de> Deserialize<'de> for Fields {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FieldsVisitor;
        impl<'de> Visitor<'de> for FieldsVisitor {
            type Value = Fields;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("scalar browser argument object")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Fields, M::Error> {
                let mut fields = BTreeMap::new();
                let mut integers = BTreeMap::new();
                while let Some(key) = map.next_key::<String>()? {
                    if fields.contains_key(&key) {
                        return Err(serde::de::Error::custom("duplicate field"));
                    }
                    let token = map.next_value::<&RawValue>()?.get();
                    // Check token shape before Value can interpret a reserved wrapper.
                    if token.starts_with(['{', '[']) || token == "null" {
                        return Err(serde::de::Error::custom("invalid field type"));
                    }
                    let value =
                        serde_json::from_str::<Value>(token).map_err(serde::de::Error::custom)?;
                    if value.is_number()
                        && let Some(integer) = exact_integer(token)
                    {
                        integers.insert(key.clone(), integer);
                    }
                    fields.insert(key, value);
                }
                Ok(Fields(BrowserRawArguments { fields, integers }))
            }
        }
        deserializer.deserialize_map(FieldsVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_evidence_preserves_the_original_decimal_value() {
        for (token, expected) in [
            ("2.0000000000000001", None),
            ("1e-9999", None),
            ("1e-2147483648", None),
            ("-1", None),
            ("\"2\"", None),
            ("true", None),
            ("-0.0", Some(0)),
            ("0e9999", Some(0)),
            ("0.002E+003", Some(2)),
            ("2000000000000000000000e-21", Some(2)),
            ("18446744073709551615.0", Some(u64::MAX)),
            ("18446744073709551616", None),
            ("1844674407370955162e1", None),
        ] {
            let raw = format!(r#"{{"\u006e": {token} }}"#);
            let args = BrowserRawArguments::parse_original(&raw).expect("scalar");
            assert_eq!(args.exact_u64("n"), expected, "{token}");
            assert!(args.exact_u64("absent").is_none());
        }
    }

    #[test]
    fn rejects_lossy_ingress_without_exposing_arguments() {
        for raw in [
            r#"{"text":"secret","text":"other"}"#,
            r#"{"text":"secret","te\u0078t":"other"}"#,
            r#"{"text":null}"#,
            r#"{"text":{}}"#,
            r#"{"text":{"$serde_json::private::RawValue":"2"}}"#,
            r#"{"text":[]}"#,
            "[]",
            "{} {}",
        ] {
            assert_eq!(
                BrowserRawArguments::parse_original(raw).expect_err("reject"),
                BrowserRawArgumentsError::Invalid
            );
        }
        let input = BrowserRawArguments::parse_original(r#"{"text":"secret"}"#).expect("valid");
        assert_eq!(input.fields()["text"], "secret");
        assert!(!format!("{input:?}").contains("secret"));
        assert_eq!(
            BrowserRawArguments::parse_original(&" ".repeat(16385)).expect_err("size"),
            BrowserRawArgumentsError::TooLarge
        );
    }
}
