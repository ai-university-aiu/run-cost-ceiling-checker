// Import the result - Purpose: The numbers to print
use crate::cost_bound::BoundResult;
// Import money printing - Purpose: Exact dollars
use crate::money::money_format_dollars;
// Import the price table - Purpose: Date and source
use crate::price_table::PriceTable;
// Import value building - Purpose: JSON reports
use serde_json::{json, Value};

// List the assumptions - Purpose: A bound is only as good as these
const ASSUMPTIONS: [&str; 4] = [
    // State enforcement - Purpose: The bound depends on it
    "The agent really enforces every declared limit.",
    // State the price rule - Purpose: Tiers are not modelled
    "Every price is the highest that can apply, including any long context price.",
    // State what is charged - Purpose: Other fees are outside
    "Only input and output tokens are charged; tool, storage and other fees are not included.",
    // State reasoning tokens - Purpose: They are billed output
    "Output tokens include any hidden reasoning tokens that are billed.",
];

// Define a function called report_writer_bound - Purpose: The bound report as a value
pub fn report_writer_bound(run_name: &str, result: &BoundResult, prices: &PriceTable, ceiling: u128) -> Value {
    // Describe each stage - Purpose: With its formula filled in
    let stages: Vec<Value> = result.stages.iter().map(|stage| {
        // Fill in the formula - Purpose: Anyone can recheck it
        let formula = format!("{} instances x {} attempts x ({} input tokens x ${} per million + {} output tokens x ${} per million) = ${}", stage.instances, stage.attempts, stage.input_tokens, money_format_dollars(stage.input_price * 1_000_000), stage.output_tokens, money_format_dollars(stage.output_price * 1_000_000), money_format_dollars(stage.bound_picodollars));
        // Build the entry - Purpose: Token counts as text so large values stay exact
        json!({"stage_name": stage.stage_name, "model": stage.model, "instances": stage.instances, "attempts": stage.attempts, "steps": stage.steps, "steps_at_context_cap": stage.steps_at_context_cap, "input_tokens_per_instance": stage.input_tokens.to_string(), "output_tokens_per_instance": stage.output_tokens.to_string(), "input_dollars": money_format_dollars(stage.input_picodollars), "output_dollars": money_format_dollars(stage.output_picodollars), "bound_dollars": money_format_dollars(stage.bound_picodollars), "formula": formula})
    // Close the stage list - Purpose: Collect the entries
    }).collect();
    // Build the report - Purpose: Verdict, both numbers, date and assumptions
    json!({"tool": "run_cost_ceiling_checker", "version": env!("CARGO_PKG_VERSION"), "command": "bound", "run_name": run_name, "price_table_date": prices.date, "price_source_note": prices.source_note, "currency": prices.currency, "ceiling_dollars": money_format_dollars(ceiling), "bound_dollars": money_format_dollars(result.bound_picodollars), "flat_bound_dollars": money_format_dollars(result.flat_bound_picodollars), "over_ceiling": result.bound_picodollars > ceiling, "stages": stages, "assumptions": ASSUMPTIONS})
}

// Define a function called report_writer_validate - Purpose: The validate report as a value
pub fn report_writer_validate(prices: &PriceTable, stage_count: Option<usize>) -> Value {
    // Build the report - Purpose: What was checked
    json!({"tool": "run_cost_ceiling_checker", "version": env!("CARGO_PKG_VERSION"), "command": "validate", "price_table_date": prices.date, "currency": prices.currency, "model_count": prices.models.len(), "limits_checked": stage_count.is_some(), "stage_count": stage_count.unwrap_or(0), "valid": true})
}

// Define a function called report_writer_clean - Purpose: Text from input files cannot forge report lines
fn report_writer_clean(value: &Value) -> String {
    // Take the text or the number - Purpose: Without quotation marks
    let text = value.as_str().map_or_else(|| value.to_string(), str::to_string);
    // Replace control characters - Purpose: No new lines or terminal codes
    text.chars().map(|letter| if letter.is_control() { ' ' } else { letter }).collect()
}

// Define a function called report_writer_text - Purpose: Either report for people
pub fn report_writer_text(report: &Value) -> String {
    // Collect the lines - Purpose: One fact per line
    let mut lines = Vec::new();
    // Print the plain fields - Purpose: In a fixed order
    for field in ["command", "run_name", "price_table_date", "price_source_note", "currency", "model_count", "stage_count", "ceiling_dollars", "bound_dollars", "flat_bound_dollars"] {
        // Print when present - Purpose: The two reports differ
        if let Some(value) = report.get(field) { lines.push(format!("{field}: {}", report_writer_clean(value))); }
    }
    // Print each stage formula - Purpose: Show the work
    for stage in report["stages"].as_array().into_iter().flatten() {
        // Print it - Purpose: Name, model and formula
        lines.push(format!("stage {} ({}): {}", report_writer_clean(&stage["stage_name"]), report_writer_clean(&stage["model"]), report_writer_clean(&stage["formula"])));
    }
    // Print each assumption - Purpose: The limits of the claim
    for assumption in report["assumptions"].as_array().into_iter().flatten() {
        // Print it - Purpose: Never hidden
        lines.push(format!("assumption: {}", report_writer_clean(assumption)));
    }
    // Print the verdict - Purpose: Last and plain
    lines.push(match report.get("over_ceiling").and_then(Value::as_bool) { Some(true) => "verdict: OVER CEILING", Some(false) => "verdict: within ceiling", None => "verdict: valid" }.to_string());
    // Join - Purpose: One text ending in a new line
    lines.join("\n") + "\n"
}
