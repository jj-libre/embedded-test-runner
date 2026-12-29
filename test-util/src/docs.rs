//! Command-line docs generated from the help of a runner.

use std::path::Path;

use clap::{Arg, CommandFactory};
use clap_markdown::MarkdownOptions;

/// Asserts that `docs/cli.md` of the crate in `crate_dir` matches the help of
/// `C`, after rewriting it if `UPDATE_DOCS` is set.
#[track_caller]
pub fn assert_cli_documented<C: CommandFactory>(crate_dir: &str) {
    let path = Path::new(crate_dir).join("docs/cli.md");
    let generated = cli_markdown::<C>();
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(&path, &generated).unwrap();
    }

    let written = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");

    assert!(
        written == generated,
        "docs/cli.md differs from the help; UPDATE_DOCS=1 cargo test rewrites it"
    );
}

/// Returns the help of `C` as Markdown.
fn cli_markdown<C: CommandFactory>() -> String {
    let options = MarkdownOptions::new()
        .title("Command line".to_string())
        .show_footer(false)
        .show_table_of_contents(false);
    let command = C::command().mut_args(with_variable_in_help);
    let markdown = clap_markdown::help_markdown_command_custom(&command, &options);

    format!("{}\n", markdown.trim_end())
}

/// Returns `arg` with its environment variable named in the help, which
/// `clap_markdown` leaves out.
fn with_variable_in_help(arg: Arg) -> Arg {
    let Some(variable) = arg
        .get_env()
        .map(|name| name.to_string_lossy().into_owned())
    else {
        return arg;
    };
    let help = arg
        .get_long_help()
        .or(arg.get_help())
        .map(ToString::to_string)
        .unwrap_or_default();

    arg.long_help(format!("{help}\n\nEnvironment variable: `{variable}`"))
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::cli_markdown;

    #[derive(Parser)]
    struct Cli {
        /// Path of the emulator.
        #[arg(long, env = "EMULATOR")]
        _emulator: String,
    }

    #[test]
    fn test_environment_variable_is_documented() {
        let markdown = cli_markdown::<Cli>();

        assert!(
            markdown.contains("Environment variable: `EMULATOR`"),
            "{markdown}"
        );
    }
}
