// Import failures - Purpose: Schema breaks are exit code two
use crate::error_model::{error_model_configuration, Outcome};
// Import price parsing - Purpose: Exact whole numbers
use crate::money::money_parse_price;
// Import the strict reader - Purpose: Refuse duplicate keys
use crate::strict_json::strict_json_parse;
// Import the reading derive - Purpose: Fixed field lists
use serde::Deserialize;
// Import the ordered map - Purpose: Stable order
use std::collections::BTreeMap;

// Set the model limit - Purpose: Bounded work
const MAXIMUM_MODELS: usize = 10_000;

// Derive reading with no unknown fields - Purpose: A typing mistake is never ignored
#[derive(Deserialize)]
// Apply the rule - Purpose: Refuse unknown fields
#[serde(deny_unknown_fields)]
// Define the file shape - Purpose: As written by the user
struct PriceFile {
    // The date - Purpose: Printed in every report
    price_table_date: String,
    // The currency - Purpose: Only one is accepted
    currency: String,
    // The source - Purpose: Optional note
    #[serde(default)]
    // Hold the note - Purpose: Empty when absent
    source_note: String,
    // The models - Purpose: One entry each
    models: Vec<ModelEntry>,
}

// Derive reading with no unknown fields - Purpose: Same rule
#[derive(Deserialize)]
// Apply the rule - Purpose: Refuse unknown fields
#[serde(deny_unknown_fields)]
// Define one model entry - Purpose: Prices as text so nothing is rounded
struct ModelEntry {
    // The name - Purpose: Matched by the limits file
    model: String,
    // Input price - Purpose: Dollars per million tokens
    input_dollars_per_million_tokens: String,
    // Output price - Purpose: Dollars per million tokens
    output_dollars_per_million_tokens: String,
    // Cache writing price - Purpose: Optional and sometimes higher than input
    cache_write_dollars_per_million_tokens: Option<String>,
}

// Derive printing - Purpose: Tests can show failures
#[derive(Debug)]
// Define one model price - Purpose: Picodollars per token
pub struct ModelPrice {
    // The dearest input rate - Purpose: A worst case takes the higher one
    pub input: u128,
    // The output rate - Purpose: Every answer token
    pub output: u128,
}

// Derive printing - Purpose: Tests can show failures
#[derive(Debug)]
// Define the loaded table - Purpose: Used by the arithmetic
pub struct PriceTable {
    // The date - Purpose: Printed
    pub date: String,
    // The currency - Purpose: Printed
    pub currency: String,
    // The source note - Purpose: Printed
    pub source_note: String,
    // Prices by name - Purpose: Lookup
    pub models: BTreeMap<String, ModelPrice>,
}

// Define a function called price_table_date_is_real - Purpose: Refuse dates that do not exist
fn price_table_date_is_real(date: &str) -> bool {
    // Check the shape - Purpose: Four, two and two digits with dashes
    let shaped = date.len() == 10 && date.bytes().enumerate().all(|(index, byte)| if index == 4 || index == 7 { byte == b'-' } else { byte.is_ascii_digit() });
    // Refuse other shapes - Purpose: Slicing below is then safe
    if !shaped { return false; }
    // Read the three numbers - Purpose: Digits were checked
    let [year, month, day] = [&date[..4], &date[5..7], &date[8..]].map(|part| part.parse::<u32>().unwrap_or(0));
    // Decide the leap year - Purpose: February length
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    // Find the month length - Purpose: Zero refuses a bad month
    let length = match month { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 => 28 + u32::from(leap), _ => 0 };
    // Check the day - Purpose: Inside the month
    day >= 1 && day <= length
}

// Define a function called price_table_load - Purpose: Bytes become a checked table
pub fn price_table_load(bytes: &[u8], name: &str) -> Outcome<PriceTable> {
    // Name failures - Purpose: Say which file
    let refuse = |reason: String| error_model_configuration(&format!("{name}: {reason}"));
    // Read the shape - Purpose: Strict reading then fixed fields
    let file: PriceFile = serde_json::from_value(strict_json_parse(bytes, name)?).map_err(|error| refuse(error.to_string()))?;
    // Check the date - Purpose: A stale table must be visible
    if !price_table_date_is_real(&file.price_table_date) { return Err(refuse("price_table_date must be a real date written as year-month-day".into())); }
    // Check the currency - Purpose: No mixing
    if file.currency != "USD" { return Err(refuse("currency must be USD".into())); }
    // Check the count - Purpose: Bounded and not empty
    if file.models.is_empty() || file.models.len() > MAXIMUM_MODELS { return Err(refuse(format!("models must hold 1 to {MAXIMUM_MODELS} entries"))); }
    // Collect the prices - Purpose: Lookup by name
    let mut models = BTreeMap::new();
    // Read each entry - Purpose: Check every price
    for entry in file.models {
        // Name the price being read - Purpose: Point at the fault
        let price = |text: &str| money_parse_price(text).map_err(|error| refuse(format!("model {}: {}", entry.model, error.message)));
        // Read the input price - Purpose: Required
        let input = price(&entry.input_dollars_per_million_tokens)?;
        // Read the cache writing price - Purpose: Zero when absent
        let cache_write = entry.cache_write_dollars_per_million_tokens.as_deref().map(price).transpose()?.unwrap_or(0);
        // Build the price - Purpose: The dearer input rate
        let value = ModelPrice { input: input.max(cache_write), output: price(&entry.output_dollars_per_million_tokens)? };
        // Refuse empty or repeated names - Purpose: One price per model
        if entry.model.is_empty() || models.insert(entry.model.clone(), value).is_some() { return Err(refuse(format!("model \"{}\" is empty or listed twice", entry.model))); }
    }
    // Return the table - Purpose: Ready to use
    Ok(PriceTable { date: file.price_table_date, currency: file.currency, source_note: file.source_note, models })
}
