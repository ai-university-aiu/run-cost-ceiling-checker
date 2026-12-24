// Import failures - Purpose: Bad addresses are unreadable input
use crate::error_model::{error_model_input, Outcome};

// Derive comparing - Purpose: The adapters branch on it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// List the platforms - Purpose: Local plus three clouds
pub enum LocationPlatform {
    // A local path - Purpose: The open source path
    Local,
    // gs addresses - Purpose: Google Cloud
    GoogleCloud,
    // s3 addresses - Purpose: Amazon
    AmazonWebServices,
    // abfss addresses - Purpose: Azure
    MicrosoftAzure,
}

// Derive printing - Purpose: Tests can show values
#[derive(Debug)]
// Define a parsed address - Purpose: The parts a store needs
pub struct ParsedLocation {
    // Platform - Purpose: Which store
    pub platform: LocationPlatform,
    // Bucket or container - Purpose: Where
    pub container: String,
    // Azure account when named - Purpose: Optional
    pub account: String,
    // Object path - Purpose: Which object
    pub path: String,
}

// Define a function called location_parse - Purpose: Read any of the four address forms
pub fn location_parse(text: &str) -> Outcome<ParsedLocation> {
    // Treat text with no scheme as a local path - Purpose: Ordinary files
    let Some((scheme, rest)) = text.split_once("://") else { return Ok(ParsedLocation { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: text.to_string() }) };
    // Choose by scheme - Purpose: Unknown schemes are refused
    let platform = match scheme { "gs" => LocationPlatform::GoogleCloud, "s3" => LocationPlatform::AmazonWebServices, "abfss" => LocationPlatform::MicrosoftAzure, _ => return Err(error_model_input(&format!("unknown address scheme {scheme}"))) };
    // Name the refusal - Purpose: One message
    let refuse = || error_model_input(&format!("the address {text} needs a container and an object path with no empty or dotted parts"));
    // Split the container from the path - Purpose: Both are needed
    let (authority, path) = rest.split_once('/').ok_or_else(refuse)?;
    // Split the Azure account - Purpose: container@account.dfs.core.windows.net
    let (container, account) = match authority.split_once('@') { Some((container, host)) if platform == LocationPlatform::MicrosoftAzure => (container, host.split('.').next().unwrap_or("")), _ => (authority, "") };
    // Refuse empty or dotted parts - Purpose: No path tricks
    if container.is_empty() || path.split('/').any(|part| part.is_empty() || part == "." || part == "..") { return Err(refuse()); }
    // Return the parts - Purpose: Ready
    Ok(ParsedLocation { platform, container: container.to_string(), account: account.to_string(), path: path.to_string() })
}
