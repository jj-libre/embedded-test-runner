# Command line

This document contains the help content for the `embedded-test-renode-runner` command-line program.

## `embedded-test-renode-runner`

Run embedded-test binaries inside the Renode emulator

**Usage:** `embedded-test-renode-runner [OPTIONS] --platform <FILE> <ELF> [LIBTEST]...`

Exit codes:

- 0: all tests passed
- 1: tests failed
- 2: the runner failed

###### **Arguments:**

* `<ELF>` — Binary under test, the first trailing argument cargo passes
* `<LIBTEST>` — libtest args (filters, `--list`, `--include-ignored`, ...)

###### **Options:**

* `--platform <FILE>` — Platform description for the board under test
* `--script <FILE>` — Extra Renode script, run after the platform and before the ELF
* `--renode <PATH>` — Renode executable. Semihosting needs 1.17.0 or later

   Environment variable: `RENODE`

  Default value: `renode`
* `--cpu <NAME>` — Name of the CPU in the platform description

  Default value: `cpu`
* `--wall-timeout <SECS>` — Wall-clock bound on Renode itself, in seconds. `--timeout` bounds the test in virtual time; raise this for suites with a large virtual budget

  Default value: `120`
* `--gdb <PORT>` — Port to serve the GDB stub on, required by `--debug` and refused without it. `--wall-timeout` does not apply, `--timeout` still does

   Environment variable: `EMBEDDED_TEST_GDB`
* `--timeout <SECS>` — Per-test timeout fallback in seconds; `#[timeout(N)]` overrides it

  Default value: `10`
* `--verbose` — Print discovered tests and venue invocations before running
* `--debug` — Select exactly one test for a debugger. An emulator holds it until the debugger connects; the host runner only names it and runs nothing

   Environment variable: `EMBEDDED_TEST_DEBUG`
