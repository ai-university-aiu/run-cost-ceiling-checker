// Define the failure kinds - Purpose: Each maps to one exit code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// List the kinds - Purpose: Bad files, unreadable files, bugs
pub enum FailureKind {
    // Configuration or schema - Purpose: Exit code two
    Configuration,
    // Unreadable input or unwritable output - Purpose: Exit code three
    Input,
    // Internal - Purpose: Exit code four
    Internal,
}

// Derive printing - Purpose: Tests can show failures
#[derive(Debug)]
// Define a failure - Purpose: A kind and a plain message
pub struct Failure {
    // Hold the kind - Purpose: Picks the exit code
    pub kind: FailureKind,
    // Hold the message - Purpose: Shown to the user
    pub message: String,
}

// Attach helpers - Purpose: One place for exit codes
impl Failure {
    // Define a function called error_model_exit_code - Purpose: The documented contract
    pub fn error_model_exit_code(&self) -> i32 {
        // Choose by kind - Purpose: Two, three or four
        match self.kind {
            // Bad content - Purpose: Two
            FailureKind::Configuration => 2,
            // Bad reading or writing - Purpose: Three
            FailureKind::Input => 3,
            // Our fault - Purpose: Four
            FailureKind::Internal => 4,
        }
    }
}

// Define the result type - Purpose: Shorter signatures
pub type Outcome<T> = Result<T, Failure>;

// Define a function called error_model_configuration - Purpose: Make an exit two failure
pub fn error_model_configuration(message: &str) -> Failure {
    // Build it - Purpose: Keep the message
    Failure { kind: FailureKind::Configuration, message: message.to_string() }
}

// Define a function called error_model_input - Purpose: Make an exit three failure
pub fn error_model_input(message: &str) -> Failure {
    // Build it - Purpose: Keep the message
    Failure { kind: FailureKind::Input, message: message.to_string() }
}

// Define a function called error_model_internal - Purpose: Make an exit four failure
pub fn error_model_internal(message: &str) -> Failure {
    // Build it - Purpose: Keep the message
    Failure { kind: FailureKind::Internal, message: message.to_string() }
}
