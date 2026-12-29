use std::num::NonZeroU16;

use clap::Parser;
use embedded_test_runner_core::{CommonArgs, EXIT_CODES};

#[derive(Parser, Debug)]
#[command(
    name = "embedded-test-qemu-runner",
    about = "Run embedded-test binaries inside QEMU",
    after_long_help = EXIT_CODES
)]
pub(crate) struct Cli {
    /// QEMU command: the emulator plus board arguments, as one shell-quoted
    /// string. Must not include `-kernel`, `-semihosting-config`, `-gdb`,
    /// `-s` or `-S`.
    #[arg(long, value_name = "COMMAND")]
    pub(crate) qemu: String,

    /// Port to serve the GDB stub on, required by `--debug` and refused without
    /// it. The timeout does not apply.
    #[arg(long, env = "EMBEDDED_TEST_GDB", value_name = "PORT")]
    pub(crate) gdb: Option<NonZeroU16>,

    #[command(flatten)]
    pub(crate) common: CommonArgs,
}

#[cfg(test)]
mod tests {
    use super::Cli;

    #[test]
    fn test_cli_documentation_is_up_to_date() {
        test_util::assert_cli_documented::<Cli>(env!("CARGO_MANIFEST_DIR"));
    }
}
