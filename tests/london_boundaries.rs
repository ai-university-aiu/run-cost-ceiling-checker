// Import the command entry point - Purpose: Drive it with a stand-in
use run_cost_ceiling_checker::command_line::command_line_execute;
// Import the error types - Purpose: The stand-in fails like real storage
use run_cost_ceiling_checker::error_model::{error_model_input, Outcome};
// Import the seam - Purpose: The boundary under test
use run_cost_ceiling_checker::storage_adapter::StorageAdapter;
// Import interior mutability - Purpose: Record calls
use std::cell::RefCell;

// Define the stand-in storage - Purpose: Records every call
struct RecordingStorage {
    // Keep the calls - Purpose: Asserted afterwards
    calls: RefCell<Vec<String>>,
    // Choose whether writing fails - Purpose: Test the failure path
    write_fails: bool,
}

// Implement the seam - Purpose: Serve fixed files
impl StorageAdapter for RecordingStorage {
    // Define reading - Purpose: Answer by name
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>> {
        // Record the call - Purpose: Order matters
        self.calls.borrow_mut().push(format!("read {location}"));
        // Answer by name - Purpose: Fixed contents
        match location {
            // The price table - Purpose: Made-up prices
            "prices" => Ok(br#"{"price_table_date":"2026-12-01","currency":"USD","models":[{"model":"m","input_dollars_per_million_tokens":"1","output_dollars_per_million_tokens":"2"}]}"#.to_vec()),
            // The limits - Purpose: Two dollars of input
            "limits" => Ok(br#"{"run_name":"r","stages":[{"stage_name":"s","model":"m","max_steps":2,"max_context_tokens":1000000,"max_output_tokens":1}]}"#.to_vec()),
            // Anything else - Purpose: Unreadable
            _ => Err(error_model_input("cannot read")),
        }
    }
    // Define writing - Purpose: Record the report
    fn storage_adapter_write_bytes(&self, location: &str, _bytes: &[u8]) -> Outcome<()> {
        // Record the call - Purpose: Asserted afterwards
        self.calls.borrow_mut().push(format!("write {location}"));
        // Fail when asked - Purpose: Unwritable output
        if self.write_fails { Err(error_model_input("cannot write")) } else { Ok(()) }
    }
}

// Define a function called run - Purpose: One call with captured output
fn run(arguments: &str, write_fails: bool) -> (i32, Vec<String>, String, String) {
    // Build the stand-in - Purpose: Fresh for each call
    let storage = RecordingStorage { calls: RefCell::new(Vec::new()), write_fails };
    // Split the arguments - Purpose: As a shell would
    let argv: Vec<String> = std::iter::once("run_cost_ceiling_checker").chain(arguments.split_whitespace()).map(String::from).collect();
    // Make the buffers - Purpose: Capture both streams
    let (mut out, mut err) = (Vec::new(), Vec::new());
    // Run the command - Purpose: Through the seam only
    let code = command_line_execute(&argv, &storage, &mut out, &mut err);
    // Return everything - Purpose: For assertions
    (code, storage.calls.into_inner(), String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the pass test - Purpose: Reads both files and writes nothing
fn test_bound_under_ceiling_reads_both_files_and_exits_zero() {
    // Run it - Purpose: Ample ceiling
    let (code, calls, out, _) = run("bound --limits limits --prices prices --ceiling_dollars 5", false);
    // Check the code and calls - Purpose: Exact boundary use
    assert_eq!((code, calls), (0, vec!["read prices".to_string(), "read limits".to_string()]));
    // Check the report - Purpose: It is printed
    assert!(out.contains("\"bound_dollars\": \"2.000004\""), "{out}");
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the output location test - Purpose: The report goes to storage, the verdict stays
fn test_over_ceiling_with_out_writes_through_storage() {
    // Run it - Purpose: Small ceiling
    let (code, calls, out, _) = run("bound --limits limits --prices prices --ceiling_dollars 1 --out report", false);
    // Check the result - Purpose: Written, finding, silent
    assert_eq!((code, calls.last().unwrap().as_str(), out.as_str()), (1, "write report", ""));
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the failure test - Purpose: A lost report is never a pass or a finding
fn test_unwritable_output_exits_three() {
    // Run it - Purpose: Writing fails
    assert_eq!(run("bound --limits limits --prices prices --ceiling_dollars 5 --out report", true).0, 3);
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the validate test - Purpose: Only the price table is needed
fn test_validate_reads_only_what_is_named() {
    // Run it - Purpose: Price table alone
    let (code, calls, _, _) = run("validate --prices prices", false);
    // Check the calls - Purpose: No limits read
    assert_eq!((code, calls), (0, vec!["read prices".to_string()]));
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the usage test - Purpose: Bad command lines touch nothing
fn test_bad_command_line_exits_two_without_reading() {
    // Try each bad line - Purpose: Missing option, unknown command, bad ceiling
    for line in ["bound --limits limits", "check --trace t", "bound --limits limits --prices prices --ceiling_dollars five"] {
        // Run it - Purpose: Capture
        let (code, calls, _, err) = run(line, false);
        // Check - Purpose: Exit two, nothing read, a message
        assert!(code == 2 && calls.is_empty() && !err.is_empty(), "{line}: {code} {calls:?}");
    }
    // Ask for help - Purpose: Help is a success
    assert_eq!(run("--help", false).0, 0);
}

// Build the cloud tests only with the feature - Purpose: The default build has no cloud code
#[cfg(feature = "cloud_storage")]
// Define the cloud tests - Purpose: Stand in for the three stores
mod cloud {
    // Import the adapter - Purpose: Under test
    use run_cost_ceiling_checker::cloud_storage::{CloudStorage, CloudStoreFactory};
    // Import the error type - Purpose: The factory signature
    use run_cost_ceiling_checker::error_model::Outcome;
    // Import parsed locations - Purpose: The factory signature
    use run_cost_ceiling_checker::location::ParsedLocation;
    // Import the seam - Purpose: Call it
    use run_cost_ceiling_checker::storage_adapter::StorageAdapter;
    // Import the size limit - Purpose: Test it
    use run_cost_ceiling_checker::strict_json::MAXIMUM_INPUT_BYTES;
    // Import the memory store - Purpose: A real store with no network
    use object_store::{memory::InMemory, ObjectStore};
    // Import shared ownership - Purpose: Stores are shared
    use std::sync::Arc;

    // Define the factory stand-in - Purpose: One memory store
    struct MemoryFactory(Arc<InMemory>);
    // Implement the factory - Purpose: Ignore the address
    impl CloudStoreFactory for MemoryFactory {
        // Define opening - Purpose: Same store every time
        fn cloud_storage_open_store(&self, _location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
            // Return it - Purpose: Shared
            Ok(self.0.clone())
        }
    }

    // Mark a test - Purpose: Run by the test harness
    #[test]
    // Define the round trip test - Purpose: All three address forms
    fn test_cloud_round_trip_missing_and_oversized() {
        // Build the adapter - Purpose: Over memory
        let storage = CloudStorage { factory: MemoryFactory(Arc::new(InMemory::new())) };
        // Try each form - Purpose: Same behaviour
        for address in ["gs://b/a.json", "s3://b/a.json", "abfss://c@acct.dfs.core.windows.net/a.json"] {
            // Write - Purpose: Store bytes
            storage.storage_adapter_write_bytes(address, b"hello").unwrap();
            // Read back - Purpose: Same bytes
            assert_eq!(storage.storage_adapter_read_bytes(address).unwrap(), b"hello");
        }
        // Read a missing object - Purpose: Exit code three
        assert_eq!(storage.storage_adapter_read_bytes("s3://b/none").unwrap_err().error_model_exit_code(), 3);
        // Store an oversized object - Purpose: One byte too many
        storage.storage_adapter_write_bytes("s3://b/big", &vec![0u8; MAXIMUM_INPUT_BYTES + 1]).unwrap();
        // Refuse it - Purpose: Size limit before the body
        assert!(storage.storage_adapter_read_bytes("s3://b/big").unwrap_err().message.contains("larger than"));
    }
}
