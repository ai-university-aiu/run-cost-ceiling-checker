// Import process running - Purpose: Check real outputs
use std::process::Command;

// Define a function called read_json - Purpose: Load a file under the crate folder
fn read_json(name: &str) -> serde_json::Value {
    // Read and parse - Purpose: Fail loudly
    serde_json::from_slice(&std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()).unwrap()
}

// Define a function called check - Purpose: One value against one schema
fn check(schema: &str, value: &serde_json::Value) {
    // Build the validator - Purpose: The published schema
    let validator = jsonschema::validator_for(&read_json(&format!("schemas/{schema}"))).unwrap();
    // Require validity - Purpose: Name the first problem
    if let Err(error) = validator.validate(value) { panic!("{schema}: {error}"); }
}

// Define a function called program_json - Purpose: Run the program and parse its report
fn program_json(arguments: &[&str]) -> serde_json::Value {
    // Run from the inputs folder - Purpose: Short names
    let output = Command::new(env!("CARGO_BIN_EXE_run_cost_ceiling_checker")).current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/conformance/inputs")).args(arguments).output().unwrap();
    // Parse - Purpose: The report is JSON
    serde_json::from_slice(&output.stdout).unwrap()
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the schema test - Purpose: Inputs and outputs match the published schemas
fn test_inputs_and_reports_match_schemas() {
    // Check the price table - Purpose: Input schema
    check("price_table.schema.json", &read_json("conformance/inputs/prices.json"));
    // Check a limits file - Purpose: Input schema
    check("run_limits.schema.json", &read_json("conformance/inputs/retries_and_copies.json"));
    // Check the bound report - Purpose: Output schema
    check("bound_report.schema.json", &program_json(&["bound", "--limits", "growth.json", "--prices", "prices.json", "--ceiling_dollars", "1"]));
    // Check the validate report - Purpose: Output schema
    check("validate_report.schema.json", &program_json(&["validate", "--prices", "prices.json", "--limits", "growth.json"]));
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the text output test - Purpose: People can read the formulas
fn test_text_report_shows_formula_date_and_verdict() {
    // Run with text output - Purpose: Over the ceiling
    let output = Command::new(env!("CARGO_BIN_EXE_run_cost_ceiling_checker")).current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/conformance/inputs")).args(["bound", "--limits", "growth.json", "--prices", "prices.json", "--ceiling_dollars", "0.1", "--output_format", "text"]).output().unwrap();
    // Read the text - Purpose: For checks
    let text = String::from_utf8(output.stdout).unwrap();
    // Check the parts - Purpose: Date, formula, both numbers, verdict
    for part in ["2026-12-01", "25000 input tokens", "0.10125", "0.195", "OVER CEILING"] {
        // Require it - Purpose: Show the text on failure
        assert!(text.contains(part), "{part}: {text}");
    }
    // Check the code - Purpose: Finding
    assert_eq!(output.status.code(), Some(1));
}
