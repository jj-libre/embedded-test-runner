# Command line

This document contains the help content for the `embedded-test-qemu-runner` command-line program.

## `embedded-test-qemu-runner`

Run embedded-test binaries inside QEMU

**Usage:** `embedded-test-qemu-runner [OPTIONS] --qemu <COMMAND> <ELF> [LIBTEST]...`

Exit codes:

- 0: all tests passed
- 1: tests failed
- 2: the runner failed

###### **Arguments:**

* `<ELF>` — Binary under test, the first trailing argument cargo passes
* `<LIBTEST>` — libtest args (filters, `--list`, `--include-ignored`, ...)

###### **Options:**

* `--qemu <COMMAND>` — QEMU command: the emulator plus board arguments, as one shell-quoted string. Must not include `-kernel`, `-semihosting-config`, `-gdb`, `-s` or `-S`
* `--gdb <PORT>` — Port to serve the GDB stub on, required by `--debug` and refused without it. The timeout does not apply

   Environment variable: `EMBEDDED_TEST_GDB`
* `--timeout <SECS>` — Per-test timeout fallback in seconds; `#[timeout(N)]` overrides it

  Default value: `10`
* `--verbose` — Print discovered tests and venue invocations before running
* `--debug` — Select exactly one test for a debugger. An emulator holds it until the debugger connects; the host runner only names it and runs nothing

   Environment variable: `EMBEDDED_TEST_DEBUG`
