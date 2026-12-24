// Import failures - Purpose: Reading and writing are exit code three
use crate::error_model::{error_model_input, Outcome};
// Import address parsing - Purpose: Cloud addresses are refused here
use crate::location::{location_parse, LocationPlatform};
// Import the size limit - Purpose: Never read more than needed
use crate::strict_json::MAXIMUM_INPUT_BYTES;
// Import reading - Purpose: Bounded reads
use std::io::Read;

// Define the storage seam - Purpose: Tests and clouds plug in here
pub trait StorageAdapter {
    // Declare reading - Purpose: At most one byte past the limit
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>>;
    // Declare writing - Purpose: Store a report
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()>;
}

// Define local storage - Purpose: The open source path
pub struct LocalStorage;

// Define a function called storage_adapter_require_local - Purpose: Say plainly that cloud support is not built
fn storage_adapter_require_local(location: &str) -> Outcome<()> {
    // Accept a plain path - Purpose: Local only
    if location_parse(location)?.platform == LocationPlatform::Local { return Ok(()); }
    // Refuse - Purpose: Name the feature
    Err(error_model_input(&format!("the location {location} needs a build with the feature cloud_storage")))
}

// Implement the seam locally - Purpose: Ordinary files
impl StorageAdapter for LocalStorage {
    // Define reading - Purpose: Bounded
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>> {
        // Refuse cloud addresses - Purpose: Local only
        storage_adapter_require_local(location)?;
        // Build the failure - Purpose: Name the file and reason
        let fail = |error: std::io::Error| error_model_input(&format!("cannot read {location}: {}", error.kind()));
        // Prepare the buffer - Purpose: Collect the bytes
        let mut bytes = Vec::new();
        // Read up to one byte past the limit - Purpose: Endless files cannot fill memory
        std::fs::File::open(location).map_err(fail)?.take(MAXIMUM_INPUT_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(fail)?;
        // Return the bytes - Purpose: Hand them over
        Ok(bytes)
    }
    // Define writing - Purpose: Whole file
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Refuse cloud addresses - Purpose: Local only
        storage_adapter_require_local(location)?;
        // Write the file - Purpose: Report failures with the reason
        std::fs::write(location, bytes).map_err(|error| error_model_input(&format!("cannot write {location}: {}", error.kind())))
    }
}
