// Import failures - Purpose: Schema breaks are exit code two
use crate::error_model::{error_model_configuration, Outcome};
// Import the strict reader - Purpose: Refuse duplicate keys
use crate::strict_json::strict_json_parse;
// Import the reading derive - Purpose: Fixed field lists
use serde::Deserialize;

// Set the stage limit - Purpose: Bounded work
const MAXIMUM_STAGES: usize = 1_000;
// Set the step limit - Purpose: Documented range
const MAXIMUM_STEPS: u64 = 1_000_000;
// Set the token limit - Purpose: Documented range
const MAXIMUM_TOKENS: u64 = 1_000_000_000;
// Set the attempt limit - Purpose: Documented range
const MAXIMUM_ATTEMPTS: u64 = 1_000;
// Set the instance limit - Purpose: Documented range
const MAXIMUM_INSTANCES: u64 = 1_000_000;

// Define a function called run_limits_one - Purpose: The default count
fn run_limits_one() -> u64 { 1 }

// Derive reading with no unknown fields - Purpose: A typing mistake is never ignored
#[derive(Debug, Deserialize)]
// Apply the rule - Purpose: Refuse unknown fields
#[serde(deny_unknown_fields)]
// Define one stage - Purpose: One agent or kind of worker
pub struct Stage {
    // The name - Purpose: Shown in the report
    pub stage_name: String,
    // The model - Purpose: Picks the price
    pub model: String,
    // Most calls per instance - Purpose: The loop limit
    pub max_steps: u64,
    // Most input tokens per call - Purpose: The context limit
    pub max_context_tokens: u64,
    // Most output tokens per call - Purpose: The answer limit
    pub max_output_tokens: u64,
    // Most billed tries per step - Purpose: Retries cost money
    #[serde(default = "run_limits_one")]
    // Hold the attempts - Purpose: One unless declared
    pub max_attempts_per_step: u64,
    // Most copies in one run - Purpose: Whole-run budget, not per agent
    #[serde(default = "run_limits_one")]
    // Hold the instances - Purpose: One unless declared
    pub max_instances: u64,
    // Input of the first call - Purpose: Optional growth model
    pub first_step_input_tokens: Option<u64>,
    // Most added input per call - Purpose: Optional growth model
    pub max_growth_tokens_per_step: Option<u64>,
}

// Derive reading with no unknown fields - Purpose: Same rule
#[derive(Debug, Deserialize)]
// Apply the rule - Purpose: Refuse unknown fields
#[serde(deny_unknown_fields)]
// Define the whole file - Purpose: A named list of stages
pub struct RunLimits {
    // The run name - Purpose: Shown in the report
    pub run_name: String,
    // The stages - Purpose: Summed
    pub stages: Vec<Stage>,
}

// Define a function called run_limits_load - Purpose: Bytes become checked limits
pub fn run_limits_load(bytes: &[u8], name: &str) -> Outcome<RunLimits> {
    // Name failures - Purpose: Say which file
    let refuse = |reason: String| error_model_configuration(&format!("{name}: {reason}"));
    // Read the shape - Purpose: Strict reading then fixed fields
    let limits: RunLimits = serde_json::from_value(strict_json_parse(bytes, name)?).map_err(|error| refuse(error.to_string()))?;
    // Check the count - Purpose: An empty run is a mistake, not a free run
    if limits.stages.is_empty() || limits.stages.len() > MAXIMUM_STAGES { return Err(refuse(format!("stages must hold 1 to {MAXIMUM_STAGES} entries"))); }
    // Remember stage names - Purpose: Find repeats
    let mut names = std::collections::BTreeSet::new();
    // Check each stage - Purpose: Every number in range
    for stage in &limits.stages {
        // Refuse empty or repeated names - Purpose: The report must be clear
        if stage.stage_name.is_empty() || !names.insert(&stage.stage_name) { return Err(refuse(format!("stage_name \"{}\" is empty or used twice", stage.stage_name))); }
        // Require both growth fields or neither - Purpose: Half a model is a guess
        if stage.first_step_input_tokens.is_some() != stage.max_growth_tokens_per_step.is_some() { return Err(refuse(format!("stage {}: give first_step_input_tokens and max_growth_tokens_per_step together", stage.stage_name))); }
        // List the ranges - Purpose: One rule for all numbers
        let ranges = [("max_steps", stage.max_steps, 1, MAXIMUM_STEPS), ("max_context_tokens", stage.max_context_tokens, 1, MAXIMUM_TOKENS), ("max_output_tokens", stage.max_output_tokens, 1, MAXIMUM_TOKENS), ("max_attempts_per_step", stage.max_attempts_per_step, 1, MAXIMUM_ATTEMPTS), ("max_instances", stage.max_instances, 1, MAXIMUM_INSTANCES), ("first_step_input_tokens", stage.first_step_input_tokens.unwrap_or(0), 0, MAXIMUM_TOKENS), ("max_growth_tokens_per_step", stage.max_growth_tokens_per_step.unwrap_or(0), 0, MAXIMUM_TOKENS)];
        // Check each range - Purpose: Name the field
        for (field, value, low, high) in ranges {
            // Refuse outside - Purpose: Exit code two
            if value < low || value > high { return Err(refuse(format!("stage {}: {field} must be from {low} to {high}", stage.stage_name))); }
        }
    }
    // Return the limits - Purpose: Ready to use
    Ok(limits)
}
