// Import the command entry point - Purpose: The program only wires the library to the process
use run_cost_ceiling_checker::command_line::command_line_execute;
// Import the seam - Purpose: Name the adapter type
use run_cost_ceiling_checker::storage_adapter::StorageAdapter;

// Build this version with the cloud feature - Purpose: All four address forms
#[cfg(feature = "cloud_storage")]
// Define a function called main_storage - Purpose: Pick the adapter
fn main_storage() -> Box<dyn StorageAdapter> {
    // Use the cloud adapter - Purpose: Local paths behave as before
    Box::new(run_cost_ceiling_checker::cloud_storage::CloudStorage { factory: run_cost_ceiling_checker::cloud_storage::EnvironmentStoreFactory })
}

// Build this version without it - Purpose: No vendor code by default
#[cfg(not(feature = "cloud_storage"))]
// Define a function called main_storage - Purpose: Pick the adapter
fn main_storage() -> Box<dyn StorageAdapter> {
    // Use local files - Purpose: The open source path
    Box::new(run_cost_ceiling_checker::storage_adapter::LocalStorage)
}

// Define the main function - Purpose: Run the library and exit with its code
fn main() {
    // Collect the arguments - Purpose: A name that is not text becomes a readable replacement
    let argv: Vec<String> = std::env::args_os().map(|argument| argument.to_string_lossy().into_owned()).collect();
    // Silence the default panic message - Purpose: No stack trace by default
    std::panic::set_hook(Box::new(|_| {}));
    // Run and catch any crash - Purpose: A crash becomes exit code four
    let code = std::panic::catch_unwind(|| command_line_execute(&argv, main_storage().as_ref(), &mut std::io::stdout(), &mut std::io::stderr())).unwrap_or_else(|_| {
        // Explain - Purpose: Short message
        eprintln!("run_cost_ceiling_checker: internal error: the program stopped unexpectedly");
        // Choose four - Purpose: Contract
        4
    });
    // Exit - Purpose: Report to the shell
    std::process::exit(code);
}
