mod entrypoint;
pub mod instruction;
pub mod processor;

pub use tpl_instruction_padding_interface::{check_id, id, ID};
pub use {
    trezoa_account_info, trezoa_cpi, trezoa_instruction, trezoa_program_entrypoint,
    trezoa_program_error, trezoa_pubkey,
};
