//! Apparatus the runner tests stand on: synthesised ELFs, process capture
//! and the check of the command-line docs.
#![expect(
    clippy::return_self_not_must_use,
    clippy::missing_panics_doc,
    reason = "scaffolding rather than API: a builder is chained in one go, and panicking is how a fixture reports failure"
)]

mod docs;
pub mod elf;
mod process;

pub use docs::assert_cli_documented;
pub use elf::{TempElf, on_disk, valid_elf};
pub use process::{Run, run, run_with_temp_dir};
