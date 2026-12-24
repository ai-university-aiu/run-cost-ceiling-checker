// Import the arithmetic - Purpose: The bound
use crate::cost_bound::cost_bound_compute;
// Import failures - Purpose: Exit codes
use crate::error_model::{error_model_internal, Outcome};
// Import ceiling parsing - Purpose: Exact money
use crate::money::money_parse_dollars;
// Import the price loader - Purpose: Read prices
use crate::price_table::price_table_load;
// Import the report builders - Purpose: Output
use crate::report_writer::{report_writer_bound, report_writer_text, report_writer_validate};
// Import the limits loader - Purpose: Read limits
use crate::run_limits::run_limits_load;
// Import the seam - Purpose: All reading and writing
use crate::storage_adapter::StorageAdapter;
// Import argument parsing - Purpose: Standard options and help
use clap::{Args, Parser, Subcommand, ValueEnum};

// Derive the parser - Purpose: Program description
#[derive(Parser)]
// Name the program - Purpose: Help and version text
#[command(name = "run_cost_ceiling_checker", version, about = "Computes the worst-case dollar cost of one agent run from declared limits")]
// Define the command line - Purpose: One subcommand
struct CommandLine {
    // Choose the command - Purpose: bound or validate
    #[command(subcommand)]
    // Hold the choice - Purpose: One command per run
    command: Command,
}

// Derive the choices - Purpose: Two commands
#[derive(Subcommand)]
// List the commands - Purpose: Gate and check
enum Command {
    /// Compute the worst-case cost and compare it with the ceiling
    Bound {
        /// Limits file
        #[arg(long)]
        // Hold the limits location - Purpose: Required
        limits: String,
        /// Price table file
        #[arg(long)]
        // Hold the prices location - Purpose: Required
        prices: String,
        /// Ceiling in dollars, such as 5 or 2.50
        #[arg(long = "ceiling_dollars")]
        // Hold the ceiling text - Purpose: Parsed exactly later
        ceiling_dollars: String,
        // Share output options - Purpose: Same for both
        #[command(flatten)]
        // Hold the output choices - Purpose: Form and place
        output: OutputOptions,
    },
    /// Check a price table and optionally a limits file
    Validate {
        /// Price table file
        #[arg(long)]
        // Hold the prices location - Purpose: Required
        prices: String,
        /// Limits file
        #[arg(long)]
        // Hold the limits location - Purpose: Optional
        limits: Option<String>,
        // Share output options - Purpose: Same for both
        #[command(flatten)]
        // Hold the output choices - Purpose: Form and place
        output: OutputOptions,
    },
}

// Derive the options - Purpose: Shared
#[derive(Args)]
// Define the output options - Purpose: Form and place
struct OutputOptions {
    /// json or text
    #[arg(long = "output_format", value_enum, default_value = "json")]
    // Hold the form - Purpose: JSON unless asked
    output_format: OutputFormat,
    /// Write the report here instead of standard output
    #[arg(long)]
    // Hold the place - Purpose: Standard output when absent
    out: Option<String>,
}

// Derive the choices - Purpose: Parsed by name
#[derive(Clone, Copy, ValueEnum)]
// List the forms - Purpose: Machines and people
enum OutputFormat {
    // Machine form - Purpose: Default
    Json,
    // People form - Purpose: Reading
    Text,
}

// Define a function called command_line_run - Purpose: Do one command and return its exit code
fn command_line_run(command: Command, storage: &dyn StorageAdapter, out: &mut dyn std::io::Write) -> Outcome<i32> {
    // Choose the command - Purpose: Each builds a report and a code
    let (report, output, code) = match command {
        // The gate - Purpose: Compare the bound with the ceiling
        Command::Bound { limits, prices, ceiling_dollars, output } => {
            // Read the ceiling first - Purpose: A bad option touches no file
            let ceiling = money_parse_dollars(&ceiling_dollars)?;
            // Load the prices - Purpose: Checked
            let table = price_table_load(&storage.storage_adapter_read_bytes(&prices)?, &prices)?;
            // Load the limits - Purpose: Checked
            let run = run_limits_load(&storage.storage_adapter_read_bytes(&limits)?, &limits)?;
            // Compute - Purpose: Both numbers
            let result = cost_bound_compute(&run, &table)?;
            // Pick the code - Purpose: Over only when strictly greater
            let code = i32::from(result.bound_picodollars > ceiling);
            // Return the report - Purpose: Printed below
            (report_writer_bound(&run.run_name, &result, &table, ceiling), output, code)
        }
        // The check - Purpose: Files are well formed
        Command::Validate { prices, limits, output } => {
            // Load the prices - Purpose: Checked
            let table = price_table_load(&storage.storage_adapter_read_bytes(&prices)?, &prices)?;
            // Start with no limits - Purpose: Optional
            let mut stage_count = None;
            // Check limits when named - Purpose: Every model priced
            if let Some(location) = limits {
                // Load them - Purpose: Checked
                let run = run_limits_load(&storage.storage_adapter_read_bytes(&location)?, &location)?;
                // Compute to find unpriced models - Purpose: Same rules as the gate
                stage_count = Some(cost_bound_compute(&run, &table)?.stages.len());
            }
            // Return the report - Purpose: Printed below
            (report_writer_validate(&table, stage_count), output, 0)
        }
    };
    // Build the text - Purpose: In the chosen form
    let text = match output.output_format {
        // Machine form - Purpose: Indented JSON
        OutputFormat::Json => serde_json::to_string_pretty(&report).map_err(|_| error_model_internal("the report could not be built"))? + "\n",
        // People form - Purpose: Lines
        OutputFormat::Text => report_writer_text(&report),
    };
    // Deliver it - Purpose: A lost report is never a pass
    match output.out {
        // To a location - Purpose: Through the seam
        Some(location) => storage.storage_adapter_write_bytes(&location, text.as_bytes())?,
        // To the stream - Purpose: Failure is exit code three
        None => out.write_all(text.as_bytes()).and_then(|()| out.flush()).map_err(|_| crate::error_model::error_model_input("cannot write the report"))?,
    }
    // Return the verdict - Purpose: Zero or one
    Ok(code)
}

// Define a function called command_line_execute - Purpose: The whole program behind streams
pub fn command_line_execute(argv: &[String], storage: &dyn StorageAdapter, out: &mut dyn std::io::Write, err: &mut dyn std::io::Write) -> i32 {
    // Parse the arguments - Purpose: Help goes to output and succeeds
    let parsed = match CommandLine::try_parse_from(argv) {
        // Good arguments - Purpose: Continue
        Ok(parsed) => parsed,
        // Help, version or a mistake - Purpose: Zero or two
        Err(error) => {
            // Choose the stream - Purpose: Errors go to the error stream
            let stream: &mut dyn std::io::Write = if error.use_stderr() { err } else { out };
            // Print the message - Purpose: Nothing more can be done if this fails
            let _ = write!(stream, "{error}");
            // Return the code - Purpose: Two for a mistake
            return i32::from(error.use_stderr()) * 2;
        }
    };
    // Run and map failures - Purpose: One line of explanation
    match command_line_run(parsed.command, storage, out) {
        // Success or finding - Purpose: Zero or one
        Ok(code) => code,
        // Failure - Purpose: Two, three or four
        Err(failure) => {
            // Explain - Purpose: Plain words
            let _ = writeln!(err, "run_cost_ceiling_checker: {}", failure.message);
            // Return the code - Purpose: Contract
            failure.error_model_exit_code()
        }
    }
}
