/// Default Account state extension instructions
pub mod instruction;

/// Default Account state extension processor
pub mod processor;

#[deprecated(
    since = "9.1.0",
    note = "Use tpl_token_2022_interface instead and remove tpl_token_2022 as a dependency"
)]
pub use tpl_token_2022_interface::extension::default_account_state::DefaultAccountState;
