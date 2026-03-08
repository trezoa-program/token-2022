//! Program implementation

use {
    trezoa_account_info::AccountInfo,
    trezoa_program_error::{ProgramError, ProgramResult},
    trezoa_pubkey::Pubkey,
};

trezoa_program_entrypoint::entrypoint!(process_instruction);
fn process_instruction(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    Err(ProgramError::InvalidInstructionData)
}
