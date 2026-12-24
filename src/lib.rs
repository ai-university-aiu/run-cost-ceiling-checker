// Declare the command line module - Purpose: Parse arguments and pick the exit code
pub mod command_line;
// Declare the bound module - Purpose: The arithmetic, with no file access
pub mod cost_bound;
// Declare the error module - Purpose: Failure kinds and exit codes
pub mod error_model;
// Declare the location module - Purpose: Read the address forms
pub mod location;
// Declare the money module - Purpose: Exact whole-number money
pub mod money;
// Declare the price table module - Purpose: Load the user's prices
pub mod price_table;
// Declare the report module - Purpose: Build the output text
pub mod report_writer;
// Declare the limits module - Purpose: Load the declared run limits
pub mod run_limits;
// Declare the storage seam - Purpose: Local files by default
pub mod storage_adapter;
// Declare the strict reader - Purpose: Refuse duplicate keys and large inputs
pub mod strict_json;

// Build the next module only with the feature - Purpose: The default build holds no vendor code
#[cfg(feature = "cloud_storage")]
// Declare the cloud adapter - Purpose: Reach the three clouds
pub mod cloud_storage;
