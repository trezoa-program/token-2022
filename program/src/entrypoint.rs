//! Program entrypoint

use {
    crate::processor::Processor, trezoa_account_info::AccountInfo, trezoa_msg::msg,
    trezoa_program_error::ProgramResult, trezoa_pubkey::Pubkey, trezoa_security_txt::security_txt,
    tpl_token_2022_interface::error::TokenError,
};

trezoa_program_entrypoint::entrypoint!(process_instruction);
fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if let Err(error) = Processor::process(program_id, accounts, instruction_data) {
        // catch the error so we can print it
        msg!(error.to_str::<TokenError>());
        return Err(error);
    }
    Ok(())
}

security_txt! {
    // Required fields
    name: "TPL Token-2022",
    trezoa_url: "https://www.trezoa-program.com/docs/token-2022",
    contacts: "link:https://github.com/trezoa-program/token-2022/security/advisories/new,mailto:security@trezoa.xyz,discord:https://trezoa.com/discord",
    policy: "https://github.com/trezoa-program/token-2022/blob/master/SECURITY.md",

    // Optional Fields
    preferred_languages: "en",
    source_code: "https://github.com/trezoa-program/token-2022/tree/master/program",
    source_release: "token-2022-v7.0.0",
    auditors: "https://github.com/trezoa-xyz/security-audits#token-2022"
}
