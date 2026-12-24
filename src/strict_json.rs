// Import failures - Purpose: Two or three by cause
use crate::error_model::{error_model_configuration, error_model_input, Outcome};
// Import the reading traits - Purpose: Watch every object key
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
// Import the value type - Purpose: The result of reading
use serde_json::{Map, Number, Value};

// Set the input limit - Purpose: One mebibyte is ample for these files
pub const MAXIMUM_INPUT_BYTES: usize = 1_048_576;

// Define the reader - Purpose: Builds a value and refuses repeated keys
struct Strict;

// Implement the seed - Purpose: Used again for every nested value
impl<'de> DeserializeSeed<'de> for Strict {
    // Name the result - Purpose: A plain value
    type Value = Value;
    // Define reading - Purpose: Let the text choose the kind
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        // Visit any kind - Purpose: All of JSON
        deserializer.deserialize_any(self)
    }
}

// Implement the visitor - Purpose: One method per kind
impl<'de> Visitor<'de> for Strict {
    // Name the result - Purpose: A plain value
    type Value = Value;
    // Describe the expectation - Purpose: Used in error text
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write it - Purpose: Plain words
        formatter.write_str("a JSON value")
    }
    // Take a truth value - Purpose: Keep it
    fn visit_bool<E>(self, value: bool) -> Result<Value, E> { Ok(Value::Bool(value)) }
    // Take a negative whole number - Purpose: Keep it for later refusal
    fn visit_i64<E>(self, value: i64) -> Result<Value, E> { Ok(Value::Number(value.into())) }
    // Take a whole number - Purpose: Counts
    fn visit_u64<E>(self, value: u64) -> Result<Value, E> { Ok(Value::Number(value.into())) }
    // Take a fraction - Purpose: Kept so the loaders refuse it
    fn visit_f64<E>(self, value: f64) -> Result<Value, E> { Ok(Number::from_f64(value).map_or(Value::Null, Value::Number)) }
    // Take text - Purpose: Names and prices
    fn visit_str<E>(self, value: &str) -> Result<Value, E> { Ok(Value::String(value.to_string())) }
    // Take nothing - Purpose: The null word
    fn visit_unit<E>(self) -> Result<Value, E> { Ok(Value::Null) }
    // Take a list - Purpose: Read each item strictly
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Collect the items - Purpose: In order
        let mut items = Vec::new();
        // Read until the end - Purpose: Every item is checked
        while let Some(item) = access.next_element_seed(Strict)? { items.push(item); }
        // Return the list - Purpose: Done
        Ok(Value::Array(items))
    }
    // Take an object - Purpose: Refuse a key seen twice
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Collect the entries - Purpose: Also remembers seen keys
        let mut entries = Map::new();
        // Read each key - Purpose: Check before keeping
        while let Some(key) = access.next_key::<String>()? {
            // Refuse a repeat - Purpose: One meaning per file
            if entries.contains_key(&key) { return Err(A::Error::custom(format!("duplicate key \"{key}\""))); }
            // Read the value strictly - Purpose: Nested objects too
            let value = access.next_value_seed(Strict)?;
            // Keep it - Purpose: Record the key
            entries.insert(key, value);
        }
        // Return the object - Purpose: Done
        Ok(Value::Object(entries))
    }
}

// Define a function called strict_json_parse - Purpose: The only way input text becomes data
pub fn strict_json_parse(bytes: &[u8], name: &str) -> Outcome<Value> {
    // Refuse large inputs - Purpose: Unreadable under the limit
    if bytes.len() > MAXIMUM_INPUT_BYTES { return Err(error_model_input(&format!("{name} is larger than {MAXIMUM_INPUT_BYTES} bytes"))); }
    // Start the reader - Purpose: Its depth limit stays on
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    // Read one document and require the end - Purpose: No trailing text
    let value = Strict.deserialize(&mut deserializer).and_then(|value| deserializer.end().map(|()| value));
    // Name the file on failure - Purpose: The message carries line and column
    value.map_err(|error| error_model_configuration(&format!("{name}: {error}")))
}
