// Import the arithmetic - Purpose: Under test
use run_cost_ceiling_checker::cost_bound::{cost_bound_compute, cost_bound_input_tokens};
// Import money helpers - Purpose: Round trips
use run_cost_ceiling_checker::money::{money_format_dollars, money_parse_dollars};
// Import the loaders - Purpose: Build inputs
use run_cost_ceiling_checker::{price_table::price_table_load, run_limits::run_limits_load};
// Import the property tools - Purpose: Random inputs
use proptest::prelude::*;

// Define a function called bound_of - Purpose: One stage bound for given limits
fn bound_of(steps: u64, cap: u64, out: u64, price: u64) -> u128 {
    // Load prices - Purpose: Same price both ways
    let table = price_table_load(format!(r#"{{"price_table_date":"2026-01-01","currency":"USD","models":[{{"model":"m","input_dollars_per_million_tokens":"{price}","output_dollars_per_million_tokens":"{price}"}}]}}"#).as_bytes(), "p").unwrap();
    // Load limits - Purpose: One stage with growth
    let limits = run_limits_load(format!(r#"{{"run_name":"r","stages":[{{"stage_name":"s","model":"m","max_steps":{steps},"max_context_tokens":{cap},"max_output_tokens":{out},"first_step_input_tokens":7,"max_growth_tokens_per_step":3}}]}}"#).as_bytes(), "l").unwrap();
    // Return the total - Purpose: Picodollars
    cost_bound_compute(&limits, &table).unwrap().bound_picodollars
}

// Declare the properties - Purpose: Many random cases
proptest! {
    // Mark a property - Purpose: Run by the harness
    #[test]
    // Define the closed form property - Purpose: Equal to adding step by step
    fn property_closed_form_equals_step_sum(steps in 1u64..300, cap in 1u64..5000, first in 0u64..6000, growth in 0u64..500) {
        // Add each step - Purpose: The slow obvious way
        let inputs: Vec<u64> = (0..steps).map(|i| (first + i * growth).min(cap)).collect();
        // Count full steps - Purpose: Same meaning as the report
        let full = inputs.iter().filter(|&&n| n == cap).count() as u64;
        // Compare - Purpose: Must match
        prop_assert_eq!(cost_bound_input_tokens(steps, cap, Some((first, growth))), (inputs.iter().map(|&n| u128::from(n)).sum::<u128>(), full));
    }
    // Mark a property - Purpose: Run by the harness
    #[test]
    // Define the monotone property - Purpose: More allowed never costs less
    fn property_raising_a_limit_never_lowers_the_bound(steps in 1u64..100, cap in 1u64..1000, out in 1u64..100, price in 0u64..50) {
        // Take the base - Purpose: Compare against it
        let base = bound_of(steps, cap, out, price);
        // Raise each in turn - Purpose: Four directions
        for raised in [bound_of(steps + 1, cap, out, price), bound_of(steps, cap + 1, out, price), bound_of(steps, cap, out + 1, price), bound_of(steps, cap, out, price + 1)] {
            // Never lower - Purpose: Soundness
            prop_assert!(raised >= base);
        }
    }
    // Mark a property - Purpose: Run by the harness
    #[test]
    // Define the money round trip - Purpose: Printing loses nothing
    fn property_money_round_trips(amount in 0u128..1_000_000_000_000_000_000u128) {
        // Print then read - Purpose: Same value
        prop_assert_eq!(money_parse_dollars(&money_format_dollars(amount)).unwrap(), amount);
    }
}
