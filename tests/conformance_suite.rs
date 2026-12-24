// Import process running - Purpose: Test the real program
use std::process::Command;

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the suite - Purpose: Every case gives the recorded code and bytes
fn test_conformance_cases() {
    // Name the folder - Purpose: Cases and inputs
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance");
    // Count the cases - Purpose: An empty folder must not pass
    let mut count = 0;
    // Visit each case - Purpose: One file each
    for entry in std::fs::read_dir(root.join("cases")).unwrap() {
        // Name the file - Purpose: For messages
        let path = entry.unwrap().path();
        // Skip recorded outputs - Purpose: Only case files
        if path.extension().is_none_or(|kind| kind != "json") { continue; }
        // Read the case - Purpose: Arguments and expectations
        let case: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        // Run the program - Purpose: From the inputs folder
        let output = Command::new(env!("CARGO_BIN_EXE_run_cost_ceiling_checker")).current_dir(root.join("inputs")).args(["bound", "--limits", case["limits"].as_str().unwrap(), "--prices", "prices.json", "--ceiling_dollars", case["ceiling_dollars"].as_str().unwrap()]).output().unwrap();
        // Check the exit code - Purpose: The contract
        assert_eq!(output.status.code().map(i64::from), case["expected_exit_code"].as_i64(), "{}", path.display());
        // Check the hand-worked numbers - Purpose: Written before the code
        if let Some(expected) = case["expected_bound_dollars"].as_str() {
            // Parse the report - Purpose: Read the numbers
            let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
            // Compare both - Purpose: Bound and flat bound
            assert_eq!((report["bound_dollars"].as_str(), report["flat_bound_dollars"].as_str()), (Some(expected), case["expected_flat_bound_dollars"].as_str()), "{}", path.display());
            // Compare the bytes - Purpose: Output never changes unnoticed
            assert_eq!(String::from_utf8(output.stdout).unwrap(), std::fs::read_to_string(path.with_extension("out")).unwrap_or_default(), "{}", path.display());
        }
        // Count it - Purpose: Guard against silence
        count += 1;
    }
    // Require all cases - Purpose: Nine exist
    assert_eq!(count, 9);
}
