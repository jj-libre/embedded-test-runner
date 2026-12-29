# Command line

This document contains the help content for the `embedded-test-host-runner` command-line program.

## `embedded-test-host-runner`

Run embedded-test binaries as native host processes

**Usage:** `embedded-test-host-runner [OPTIONS] <ELF> [LIBTEST]...`

Exit codes:

- 0: all tests passed
- 1: tests failed
- 2: the runner failed

###### **Arguments:**

* `<ELF>` — Binary under test, the first trailing argument cargo passes
* `<LIBTEST>` — libtest args (filters, `--list`, `--include-ignored`, ...)

###### **Options:**

* `--timeout <SECS>` — Per-test timeout fallback in seconds; `#[timeout(N)]` overrides it

  Default value: `10`
* `--verbose` — Print discovered tests and venue invocations before running
* `--debug` — Select exactly one test for a debugger. An emulator holds it until the debugger connects; the host runner only names it and runs nothing

   Environment variable: `EMBEDDED_TEST_DEBUG`
