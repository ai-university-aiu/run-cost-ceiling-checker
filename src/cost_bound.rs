// Import failures - Purpose: Unknown models and overflow
use crate::error_model::{error_model_configuration, Outcome};
// Import prices - Purpose: Lookup by model
use crate::price_table::PriceTable;
// Import limits - Purpose: The declared run
use crate::run_limits::RunLimits;

// Define a function called cost_bound_input_tokens - Purpose: Total input of one instance and how many steps are full
pub fn cost_bound_input_tokens(steps: u64, cap: u64, growth: Option<(u64, u64)>) -> (u128, u64) {
    // Widen the numbers - Purpose: No overflow inside the ranges of the limits
    let (all, full) = (u128::from(steps), u128::from(cap));
    // Assume every step is full without growth - Purpose: The worst case
    let Some((first, added)) = growth else { return (all * full, steps) };
    // Handle a first step at the cap - Purpose: Nothing can grow
    if first >= cap { return (all * full, steps) }
    // Count the steps under the cap - Purpose: Rounded up division
    let below = if added == 0 { steps } else { (cap - first).div_ceil(added).min(steps) };
    // Widen the count - Purpose: For the series
    let under = u128::from(below);
    // Sum the rising steps and then the full ones - Purpose: Arithmetic series without a loop
    (under * u128::from(first) + u128::from(added) * (under * under.saturating_sub(1) / 2) + (all - under) * full, steps - below)
}

// Derive printing - Purpose: Tests can show results
#[derive(Debug)]
// Define one stage result - Purpose: Every number needed to recheck by hand
pub struct StageBound {
    // Stage name - Purpose: Identify it
    pub stage_name: String,
    // Model - Purpose: Identify the price
    pub model: String,
    // Instances - Purpose: Multiplier
    pub instances: u64,
    // Attempts - Purpose: Multiplier
    pub attempts: u64,
    // Steps - Purpose: Per instance
    pub steps: u64,
    // Steps at the context cap - Purpose: Shows how much is full
    pub steps_at_context_cap: u64,
    // Input tokens of one instance and attempt - Purpose: Before multipliers
    pub input_tokens: u128,
    // Output tokens of one instance and attempt - Purpose: Before multipliers
    pub output_tokens: u128,
    // Input rate - Purpose: Picodollars per token
    pub input_price: u128,
    // Output rate - Purpose: Picodollars per token
    pub output_price: u128,
    // Input money - Purpose: After multipliers
    pub input_picodollars: u128,
    // Output money - Purpose: After multipliers
    pub output_picodollars: u128,
    // Stage total - Purpose: Sum of the two
    pub bound_picodollars: u128,
}

// Derive printing - Purpose: Tests can show results
#[derive(Debug)]
// Define the run result - Purpose: Both numbers side by side
pub struct BoundResult {
    // The bound - Purpose: Uses the growth fields
    pub bound_picodollars: u128,
    // The flat bound - Purpose: Full context at every step
    pub flat_bound_picodollars: u128,
    // Stage details - Purpose: In file order
    pub stages: Vec<StageBound>,
}

// Define a function called cost_bound_compute - Purpose: The largest cost of one run
pub fn cost_bound_compute(limits: &RunLimits, prices: &PriceTable) -> Outcome<BoundResult> {
    // Name overflow - Purpose: A number is never allowed to wrap
    let overflow = || error_model_configuration("the bound is too large to compute; check the limits and prices");
    // Start the totals - Purpose: Nothing yet
    let mut result = BoundResult { bound_picodollars: 0, flat_bound_picodollars: 0, stages: Vec::new() };
    // Visit each stage - Purpose: A run may hold several agents
    for stage in &limits.stages {
        // Find the price - Purpose: Never guessed
        let price = prices.models.get(&stage.model).ok_or_else(|| error_model_configuration(&format!("stage {}: model \"{}\" has no price in the price table", stage.stage_name, stage.model)))?;
        // Take the growth model when declared - Purpose: Both fields or neither
        let growth = stage.first_step_input_tokens.zip(stage.max_growth_tokens_per_step);
        // Count the input - Purpose: One instance, one attempt
        let (input_tokens, steps_at_context_cap) = cost_bound_input_tokens(stage.max_steps, stage.max_context_tokens, growth);
        // Count the output - Purpose: Every answer in full
        let output_tokens = u128::from(stage.max_steps) * u128::from(stage.max_output_tokens);
        // Count the repeats - Purpose: Copies and retries are billed
        let repeats = u128::from(stage.max_instances) * u128::from(stage.max_attempts_per_step);
        // Define the money for some tokens - Purpose: Checked multiplication
        let money = |tokens: u128, rate: u128| tokens.checked_mul(rate).and_then(|once| once.checked_mul(repeats)).ok_or_else(overflow);
        // Price the input - Purpose: Bound
        let input_picodollars = money(input_tokens, price.input)?;
        // Price the output - Purpose: Both bounds
        let output_picodollars = money(output_tokens, price.output)?;
        // Price the full context input - Purpose: Flat bound
        let flat_input = money(u128::from(stage.max_steps) * u128::from(stage.max_context_tokens), price.input)?;
        // Total the stage - Purpose: Checked addition
        let bound_picodollars = input_picodollars.checked_add(output_picodollars).ok_or_else(overflow)?;
        // Add to the bound - Purpose: Checked addition
        result.bound_picodollars = result.bound_picodollars.checked_add(bound_picodollars).ok_or_else(overflow)?;
        // Add to the flat bound - Purpose: Checked addition
        result.flat_bound_picodollars = flat_input.checked_add(output_picodollars).and_then(|flat| result.flat_bound_picodollars.checked_add(flat)).ok_or_else(overflow)?;
        // Keep the details - Purpose: For the report
        result.stages.push(StageBound { stage_name: stage.stage_name.clone(), model: stage.model.clone(), instances: stage.max_instances, attempts: stage.max_attempts_per_step, steps: stage.max_steps, steps_at_context_cap, input_tokens, output_tokens, input_price: price.input, output_price: price.output, input_picodollars, output_picodollars, bound_picodollars });
    }
    // Return the result - Purpose: Done
    Ok(result)
}
