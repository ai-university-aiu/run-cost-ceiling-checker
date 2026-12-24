// Build only with the cloud feature - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Import process running - Purpose: Drive the real program
use std::process::Command;

// Define a function called enabled - Purpose: Never touch the network unless asked
fn enabled() -> bool {
    // Read the switch - Purpose: Explicit opt in
    let on = std::env::var("EMULATOR_TESTS").as_deref() == Ok("1");
    // Say when skipped - Purpose: Never silent
    if !on { println!("skipped: set EMULATOR_TESTS=1 to run emulator tests"); }
    // Return the choice - Purpose: Callers leave early
    on
}

// Define a function called program - Purpose: Run with dummy settings for localhost only
fn program(settings: &[(&str, &str)], arguments: &[&str]) -> (i32, String, String) {
    // Start the command - Purpose: Clean environment so no real credential is used
    let mut command = Command::new(env!("CARGO_BIN_EXE_run_cost_ceiling_checker"));
    // Set the folder and arguments - Purpose: Local inputs by short name
    command.current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/conformance/inputs")).env_clear().envs(settings.iter().copied()).args(arguments);
    // Run it - Purpose: Capture everything
    let output = command.output().unwrap();
    // Return the parts - Purpose: For assertions
    (output.status.code().unwrap_or(-1), String::from_utf8_lossy(&output.stdout).into(), String::from_utf8_lossy(&output.stderr).into())
}

// Define a function called curl - Purpose: Seed and create containers without the adapter
fn curl(arguments: &[&str]) -> bool {
    // Run curl - Purpose: Report success
    Command::new("curl").args(["--silent", "--fail", "--output", "/dev/null"]).args(arguments).status().unwrap().success()
}

// Define the Amazon settings - Purpose: Dummy keys and the local emulator
const AMAZON: &[(&str, &str)] = &[("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ALLOW_HTTP", "true"), ("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "dummy"), ("AWS_SECRET_ACCESS_KEY", "dummy")];
// Define the Azure settings - Purpose: The public development account of the emulator
const AZURE: &[(&str, &str)] = &[("AZURE_STORAGE_USE_EMULATOR", "true")];
// Define the Google settings - Purpose: The local emulator
const GOOGLE: &[(&str, &str)] = &[("STORAGE_EMULATOR_HOST", "127.0.0.1:4443")];

// Define a function called round_trip - Purpose: Write a report to a store, then read an input from it
fn round_trip(settings: &[(&str, &str)], address: &str) {
    // Write a report to the store - Purpose: The limits file doubles as a stored object later
    let (code, _, error) = program(settings, &["bound", "--limits", "growth.json", "--prices", "prices.json", "--ceiling_dollars", "1", "--out", address]);
    // Require success - Purpose: The write worked
    assert_eq!(code, 0, "{error}");
    // Read it back as a price table - Purpose: A report is not a price table, so exit two proves the bytes were read
    let (code, _, error) = program(settings, &["validate", "--prices", address]);
    // Require the schema refusal - Purpose: Not exit three, so the read worked
    assert_eq!(code, 2, "{error}");
    // Require the field name - Purpose: It saw the report's own content
    assert!(error.contains("tool") || error.contains("unknown"), "{error}");
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the Amazon test - Purpose: moto on port 5001
fn test_amazon_emulator() {
    // Leave unless asked - Purpose: No network by default
    if !enabled() { return; }
    // Create the bucket - Purpose: Unique to this tool; it may already exist
    let _ = curl(&["-X", "PUT", "http://127.0.0.1:5001/run-cost-ceiling-checker-test"]);
    // Do the round trip - Purpose: Write then read
    round_trip(AMAZON, "s3://run-cost-ceiling-checker-test/report.json");
}

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the Azure test - Purpose: Azurite on port 10000
fn test_azure_emulator() {
    // Leave unless asked - Purpose: No network by default
    if !enabled() { return; }
    // Create the container - Purpose: Signed with the public development key through the Python helper
    let status = Command::new("python3").args(["-I", "-c", CREATE_CONTAINER, "run-cost-ceiling-checker-test"]).status().unwrap();
    // Require it - Purpose: Created or already there
    assert!(status.success());
    // Do the round trip - Purpose: Write then read
    round_trip(AZURE, "abfss://run-cost-ceiling-checker-test/report.json");
}

// Define the helper script - Purpose: Azurite needs a signed request to make a container
const CREATE_CONTAINER: &str = r#"
import base64,hashlib,hmac,sys,urllib.request,urllib.error,email.utils
a='devstoreaccount1';n=sys.argv[1]
k=base64.b64decode('Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==')
d=email.utils.formatdate(usegmt=True)
s=f'PUT\n\n\n\n\n\n\n\n\n\n\n\nx-ms-date:{d}\nx-ms-version:2021-08-06\n/{a}/{a}/{n}\nrestype:container'
g=base64.b64encode(hmac.new(k,s.encode(),hashlib.sha256).digest()).decode()
q=urllib.request.Request(f'http://127.0.0.1:10000/{a}/{n}?restype=container',method='PUT',headers={'x-ms-date':d,'x-ms-version':'2021-08-06','Authorization':f'SharedKey {a}:{g}','Content-Length':'0'})
try: urllib.request.urlopen(q)
except urllib.error.HTTPError as e:
    if e.code!=409: raise
"#;

// Mark a test - Purpose: Run by the test harness
#[test]
// Define the Google read test - Purpose: fake-gcs-server on port 4443; its uploads are refused
fn test_google_emulator_read() {
    // Leave unless asked - Purpose: No network by default
    if !enabled() { return; }
    // Create the bucket - Purpose: Unique to this tool; it may already exist
    let _ = curl(&["-H", "Content-Type: application/json", "-d", r#"{"name":"run-cost-ceiling-checker-test"}"#, "http://127.0.0.1:4443/storage/v1/b?project=dummy"]);
    // Seed the price table - Purpose: Without the adapter
    assert!(curl(&["-H", "Content-Type: application/json", "--data-binary", concat!("@", env!("CARGO_MANIFEST_DIR"), "/conformance/inputs/prices.json"), "http://127.0.0.1:4443/upload/storage/v1/b/run-cost-ceiling-checker-test/o?uploadType=media&name=prices.json"]));
    // Read it through the adapter - Purpose: Proves Google reads
    let (code, out, error) = program(GOOGLE, &["validate", "--prices", "gs://run-cost-ceiling-checker-test/prices.json"]);
    // Require success - Purpose: Two models seen
    assert!(code == 0 && out.contains("\"model_count\": 2"), "{code} {out} {error}");
}
