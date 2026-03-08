/// Confidential Mint-Burn Extension instructions
pub mod instruction;

/// Confidential Mint-Burn Extension processor
pub mod processor;

/// Confidential Mint-Burn proof verification
pub mod verify_proof;

/// Confidential Mint Burn Extension supply information needed for instructions
#[cfg(not(target_os = "trezoa"))]
pub mod account_info;

/// Confidential mint-burn mint configuration
#[deprecated(
    since = "9.1.0",
    note = "Use tpl_token_2022_interface instead and remove tpl_token_2022 as a dependency"
)]
pub use tpl_token_2022_interface::extension::confidential_mint_burn::ConfidentialMintBurn;
