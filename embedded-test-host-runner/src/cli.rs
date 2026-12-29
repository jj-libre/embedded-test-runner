use clap::Parser;
use embedded_test_runner_core::{CommonArgs, EXIT_CODES};

#[derive(Parser, Debug)]
#[command(
    name = "embedded-test-host-runner",
    about = "Run embedded-test binaries as native host processes",
    after_long_help = EXIT_CODES
)]
pub(crate) struct Cli {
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
