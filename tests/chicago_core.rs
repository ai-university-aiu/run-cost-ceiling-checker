// Import the arithmetic - Purpose: Check real results
use run_cost_ceiling_checker::cost_bound::{cost_bound_compute, cost_bound_input_tokens};
// Import money helpers - Purpose: Check exact conversion
use run_cost_ceiling_checker::money::{money_format_dollars, money_parse_dollars, money_parse_price};
// Import the price loader - Purpose: Check refusals
use run_cost_ceiling_checker::price_table::price_table_load;
// Import the limits loader - Purpose: Check refusals
use run_cost_ceiling_checker::run_limits::run_limits_load;
// Import the strict reader - Purpose: Check duplicate and size refusals
use run_cost_ceiling_checker::strict_json::{strict_json_parse, MAXIMUM_INPUT_BYTES};

// Define a small price table - Purpose: Made-up prices for tests
const PRICES: &str = r#"{"price_table_date":"2026-12-01","currency":"USD","models":[{"model":"m","input_dollars_per_million_tokens":"1","output_dollars_per_million_tokens":"2"}]}"#;

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the price conversion test - Purpose: Six digits after the point are exact
fn test_price_text_becomes_picodollars_per_token() {
    // Check a two digit price - Purpose: Common case
    assert_eq!(money_parse_price("3.75").unwrap(), 3_750_000);
    // Check the smallest step - Purpose: Precision limit
    assert_eq!(money_parse_price("0.000001").unwrap(), 1);
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the refusal test - Purpose: No rounding and no odd forms
fn test_bad_money_text_is_refused() {
    // Try each bad text - Purpose: Every one is refused
    for text in ["", "-1", "1e3", "1.", ".5", "0.0000001", "1,5", " 1", "1000001", "99999999999999999999999999999999999999999"] {
        // Expect refusal - Purpose: Exit code two
        assert_eq!(money_parse_price(text).unwrap_err().error_model_exit_code(), 2, "{text}");
    }
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the formatting test - Purpose: At least two digits after the point
fn test_dollars_print_without_rounding() {
    // Check whole dollars - Purpose: Padding
    assert_eq!(money_format_dollars(money_parse_dollars("5").unwrap()), "5.00");
    // Check the smallest amount - Purpose: Nothing is lost
    assert_eq!(money_format_dollars(1), "0.000000000001");
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the series test - Purpose: Hand-worked token counts
fn test_input_tokens_match_hand_worked_numbers() {
    // No growth - Purpose: Every step is full
    assert_eq!(cost_bound_input_tokens(3, 1000, None), (3000, 3));
    // Growth below the cap - Purpose: 1000, 3000, 5000, 7000, 9000
    assert_eq!(cost_bound_input_tokens(5, 10000, Some((1000, 2000))), (25000, 0));
    // Growth reaching the cap - Purpose: 1000, 3000, 4000, 4000, 4000
    assert_eq!(cost_bound_input_tokens(5, 4000, Some((1000, 2000))), (16000, 3));
    // First step already full - Purpose: Capped at once
    assert_eq!(cost_bound_input_tokens(4, 100, Some((500, 0))), (400, 4));
    // Zero growth - Purpose: Flat at the first size
    assert_eq!(cost_bound_input_tokens(4, 100, Some((10, 0))), (40, 0));
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the loader refusal test - Purpose: Each schema break is exit code two
fn test_bad_price_tables_are_refused() {
    // List the breaks - Purpose: Date, currency, unknown field, repeated model, empty list, number price
    let breaks = [PRICES.replace("2026-12-01", "2026-02-30"), PRICES.replace("USD", "EUR"), PRICES.replace("\"currency\"", "\"extra\":1,\"currency\""), PRICES.replace("}]", "},{\"model\":\"m\",\"input_dollars_per_million_tokens\":\"1\",\"output_dollars_per_million_tokens\":\"2\"}]"), r#"{"price_table_date":"2026-12-01","currency":"USD","models":[]}"#.to_string(), PRICES.replace("\"1\"", "1")];
    // Try each one - Purpose: All refused
    for text in breaks {
        // Expect refusal - Purpose: Never guess
        assert_eq!(price_table_load(text.as_bytes(), "p").unwrap_err().error_model_exit_code(), 2, "{text}");
    }
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the limits refusal test - Purpose: Out of range and half-given growth
fn test_bad_limits_are_refused() {
    // Make a good stage - Purpose: Base for breaks
    let good = r#"{"run_name":"r","stages":[{"stage_name":"s","model":"m","max_steps":2,"max_context_tokens":10,"max_output_tokens":5}]}"#;
    // Accept the good one - Purpose: Defaults are one
    assert_eq!(run_limits_load(good.as_bytes(), "l").unwrap().stages[0].max_instances, 1);
    // List the breaks - Purpose: Zero, fraction, too large, half growth, empty, repeated stage
    let breaks = [good.replace(":2,", ":0,"), good.replace(":2,", ":2.5,"), good.replace(":2,", ":1000001,"), good.replace(":5}", ":5,\"first_step_input_tokens\":1}"), r#"{"run_name":"r","stages":[]}"#.to_string(), good.replace("}]", "},{\"stage_name\":\"s\",\"model\":\"m\",\"max_steps\":2,\"max_context_tokens\":10,\"max_output_tokens\":5}]")];
    // Try each one - Purpose: All refused
    for text in breaks {
        // Expect refusal - Purpose: Exit code two
        assert_eq!(run_limits_load(text.as_bytes(), "l").unwrap_err().error_model_exit_code(), 2, "{text}");
    }
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the strict reading test - Purpose: Duplicate keys, depth and size
fn test_strict_reader_refuses_duplicates_and_large_inputs() {
    // Read a nested duplicate - Purpose: Any depth counts
    let error = strict_json_parse(b"{\"a\":[{\"k\":1,\"k\":2}]}", "f").unwrap_err();
    // Name the key - Purpose: The user can find it
    assert!(error.message.contains("duplicate key \"k\""), "{}", error.message);
    // Refuse deep nesting - Purpose: No stack overflow
    assert!(strict_json_parse("[".repeat(100_000).as_bytes(), "f").is_err());
    // Refuse trailing text - Purpose: One document only
    assert!(strict_json_parse(b"{} {}", "f").is_err());
    // Refuse a large input - Purpose: Unreadable under the limit
    assert_eq!(strict_json_parse(&vec![b' '; MAXIMUM_INPUT_BYTES + 1], "f").unwrap_err().error_model_exit_code(), 3);
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the overflow test - Purpose: Never wrap a number
fn test_overflow_is_an_error() {
    // Make a huge price table - Purpose: Largest price
    let table = price_table_load(PRICES.replace("\"1\"", "\"1000000\"").as_bytes(), "p").unwrap();
    // Make many huge stages - Purpose: The sum passes the number type
    let stages: Vec<String> = (0..1000).map(|i| format!(r#"{{"stage_name":"s{i}","model":"m","max_steps":1000000,"max_context_tokens":1000000000,"max_output_tokens":1,"max_attempts_per_step":1000,"max_instances":1000000}}"#)).collect();
    // Load them - Purpose: All are in range
    let limits = run_limits_load(format!(r#"{{"run_name":"r","stages":[{}]}}"#, stages.join(",")).as_bytes(), "l").unwrap();
    // Expect an error - Purpose: Exit code two
    assert_eq!(cost_bound_compute(&limits, &table).unwrap_err().error_model_exit_code(), 2);
}
