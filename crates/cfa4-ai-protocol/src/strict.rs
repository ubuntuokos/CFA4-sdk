// SPDX-License-Identifier: MIT OR Apache-2.0
//! The JSON shape rules that derived deserializers do not enforce: no duplicate
//! keys, at most [`MAX_DEPTH`] levels, no `null` and no array standing in for an
//! object outside the free-form `params`, and integral floats read as integers.

use std::fmt;

use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

/// Deepest object/array nesting of one message, the message itself included.
const MAX_DEPTH: usize = 64;

/// The top-level fields that are arrays in the schema.
const ARRAY_FIELDS: [&str; 4] = ["impls", "devices", "features", "loaded"];

/// Parses one message into a value that obeys the shape rules.
pub(crate) fn parse(line: &[u8]) -> Result<Value, serde_json::Error> {
    let mut deserializer = serde_json::Deserializer::from_slice(line);
    let value = Unique(1).deserialize(&mut deserializer)?;
    deserializer.end()?;
    let Value::Object(fields) = value else {
        return Err(de::Error::custom("a message is a JSON object"));
    };
    let mut message = Map::new();
    for (key, value) in fields {
        let value = match value {
            Value::Object(params) if key == "params" => Value::Object(params),
            Value::Array(items) if ARRAY_FIELDS.contains(&key.as_str()) => {
                let objects = key == "loaded";
                let mut checked = Vec::new();
                for item in items {
                    if objects && !item.is_object() {
                        return Err(de::Error::custom("expected an object"));
                    }
                    checked.push(typed(item)?);
                }
                Value::Array(checked)
            }
            other => typed(other)?,
        };
        message.insert(key, value);
    }
    Ok(Value::Object(message))
}

/// A value of a typed field. The recursion is bounded by [`MAX_DEPTH`].
fn typed(value: Value) -> Result<Value, serde_json::Error> {
    match value {
        Value::Null => Err(de::Error::custom("null is not allowed")),
        Value::Array(_) => Err(de::Error::custom("unexpected array")),
        Value::Number(number) => Ok(Value::Number(integral(number))),
        Value::Object(fields) => {
            let mut checked = Map::new();
            for (key, value) in fields {
                checked.insert(key, typed(value)?);
            }
            Ok(Value::Object(checked))
        }
        other => Ok(other),
    }
}

/// `2.0` is a valid `integer` for JSON Schema.
fn integral(number: Number) -> Number {
    if !number.is_f64() {
        return number;
    }
    // The Display form of an integral f64 is its exact decimal value.
    let parsed = number
        .as_f64()
        .filter(|f| f.fract() == 0.0)
        .map(|f| format!("{:.0}", f + 0.0))
        .and_then(|text| {
            let unsigned = text.parse::<u64>().ok().map(Number::from);
            unsigned.or_else(|| text.parse::<i64>().ok().map(Number::from))
        });
    parsed.unwrap_or(number)
}

/// Builds a [`Value`] at the given depth, refusing duplicate keys.
#[derive(Clone, Copy)]
struct Unique(usize);

impl Unique {
    fn inner<E: de::Error>(self) -> Result<Self, E> {
        if self.0 > MAX_DEPTH {
            return Err(E::custom("nested too deeply"));
        }
        Ok(Self(self.0.saturating_add(1)))
    }
}

impl<'de> DeserializeSeed<'de> for Unique {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Unique {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let inner = self.inner()?;
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(inner)? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let inner = self.inner()?;
        let mut fields = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value_seed(inner)?;
            if fields.insert(key, value).is_some() {
                return Err(de::Error::custom("duplicate key"));
            }
        }
        Ok(Value::Object(fields))
    }
}
