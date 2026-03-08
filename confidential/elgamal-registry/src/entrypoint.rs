//! Program entrypoint

#![cfg(all(target_os = "trezoa", not(feature = "no-entrypoint")))]

use {
    trezoa_account_info::AccountInfo, trezoa_program_error::ProgramResult, trezoa_pubkey::Pubkey,
    trezoa_security_txt::security_txt,
};

trezoa_program_entrypoint::entrypoint!(process_instruction);
fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    crate::processor::process_instruction(program_id, accounts, instruction_data)
}

security_txt! {
    // Required fields
    name: "TPL ElGamal Registry",
    trezoa_url: "https://trezoa-program.com",
    contacts: "link:https://github.com/trezoa-program/token-2022/security/advisories/new,mailto:security@trezoa.xyz,discord:https://trezoa.com/discord",
    policy: "https://github.com/trezoa-program/token-2022/blob/master/SECURITY.md",

    // Optional Fields
    preferred_languages: "en",
    source_code: "https://github.com/trezoa-program/token-2022/tree/master/confidential/elgamal-registry"
}
