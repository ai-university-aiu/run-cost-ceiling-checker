// Import failures - Purpose: Bad text is exit code two
use crate::error_model::{error_model_configuration, Outcome};

// Set the picodollars in a dollar - Purpose: One dollar per million tokens is one million picodollars per token
pub const PICODOLLARS_PER_DOLLAR: u128 = 1_000_000_000_000;
// Set the largest price - Purpose: One million dollars per million tokens
pub const MAXIMUM_PRICE_DOLLARS: u128 = 1_000_000;
// Set the largest ceiling - Purpose: Far above any real budget and safe to hold
pub const MAXIMUM_CEILING_DOLLARS: u128 = 1_000_000_000_000_000_000_000;

// Define a function called money_parse_scaled - Purpose: Read a plain decimal as a whole number
fn money_parse_scaled(text: &str, digits: usize, maximum: u128) -> Outcome<u128> {
    // Name the refusal - Purpose: One message for every bad form
    let refuse = || error_model_configuration(&format!("\"{}\" is not a plain decimal number from 0 to {maximum} with at most {digits} digits after the point", text.chars().take(60).collect::<String>()));
    // Split at the point - Purpose: Whole and fraction parts
    let (whole, fraction) = match text.split_once('.') {
        // A point with digits after it - Purpose: Keep both
        Some((whole, fraction)) if !fraction.is_empty() => (whole, fraction),
        // A point with nothing after it - Purpose: Refused
        Some(_) => return Err(refuse()),
        // No point - Purpose: Whole number
        None => (text, ""),
    };
    // Refuse odd characters and lengths - Purpose: No sign, no exponent, no spaces
    if whole.is_empty() || fraction.len() > digits || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) {
        // Report it - Purpose: Exit code two
        return Err(refuse());
    }
    // Read the whole part - Purpose: Too many digits fails here
    let whole: u128 = whole.parse().map_err(|_| refuse())?;
    // Read the fraction padded to full width - Purpose: Exact scaling
    let fraction: u128 = format!("{fraction:0<digits$}").parse().map_err(|_| refuse())?;
    // Find the scale - Purpose: Ten to the digits
    let scale = 10u128.pow(digits as u32);
    // Refuse values above the maximum - Purpose: Keeps arithmetic in range
    if whole > maximum || (whole == maximum && fraction > 0) {
        // Report it - Purpose: Exit code two
        return Err(refuse());
    }
    // Combine - Purpose: One whole number
    Ok(whole * scale + fraction)
}

// Define a function called money_parse_price - Purpose: Dollars per million tokens become picodollars per token
pub fn money_parse_price(text: &str) -> Outcome<u128> {
    // Scale by one million - Purpose: Six digits after the point
    money_parse_scaled(text, 6, MAXIMUM_PRICE_DOLLARS)
}

// Define a function called money_parse_dollars - Purpose: Dollars become picodollars
pub fn money_parse_dollars(text: &str) -> Outcome<u128> {
    // Scale by one million million - Purpose: Twelve digits after the point
    money_parse_scaled(text, 12, MAXIMUM_CEILING_DOLLARS)
}

// Define a function called money_format_dollars - Purpose: Print exactly with at least two decimals
pub fn money_format_dollars(picodollars: u128) -> String {
    // Write all twelve decimals - Purpose: Nothing is rounded
    let fraction = format!("{:012}", picodollars % PICODOLLARS_PER_DOLLAR);
    // Trim trailing zeros but keep two - Purpose: Readable money
    let keep = fraction.trim_end_matches('0').len().max(2);
    // Join the parts - Purpose: Final text
    format!("{}.{}", picodollars / PICODOLLARS_PER_DOLLAR, &fraction[..keep])
}
