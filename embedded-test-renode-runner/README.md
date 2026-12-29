# embedded-test-renode-runner

[![crates.io](https://img.shields.io/crates/v/embedded-test-renode-runner)](https://crates.io/crates/embedded-test-renode-runner)
[![CI](https://img.shields.io/github/actions/workflow/status/jj-libre/embedded-test-runner/ci.yml?branch=main&label=CI)](https://github.com/jj-libre/embedded-test-runner/actions/workflows/ci.yml)
[![coverage](https://codecov.io/gh/jj-libre/embedded-test-runner/graph/badge.svg?component=renode)](https://app.codecov.io/gh/jj-libre/embedded-test-runner/tree/main/embedded-test-renode-runner)
[![licence](https://img.shields.io/crates/l/embedded-test-renode-runner)](https://github.com/jj-libre/embedded-test-runner#licence)

A Cargo runner that executes [`embedded-test`](https://github.com/probe-rs/embedded-test)
suites inside [Renode](https://renode.io).

## Installation

```bash
cargo install embedded-test-renode-runner          # from crates.io
cargo install --path embedded-test-renode-runner   # from a checkout of this repo
```

Renode must be **1.17.0** or later. Semihosting needs `CPU.SemihostingHandler`,
which earlier releases lack; there the run fails with
`Error E04: Could not resolve type: 'CPU.SemihostingHandler'`.

## Usage

```toml
# .cargo/config.toml
[target.thumbv7m-none-eabi]
runner = [
  "embedded-test-renode-runner",
  "--platform", "cortex-m.repl",
  "--timeout", "10",
]
```

```bash
cargo test --target thumbv7m-none-eabi
```

### Flags

The [command-line reference](docs/cli.md) lists all flags and exit codes.

`--timeout` is virtual time, enforced by Renode's `RunFor`, so it does not
depend on host speed. `--wall-timeout` only catches Renode getting stuck; raise
it for suites with a large virtual budget.

`--cpu` is needed because the runner addresses the semihosting handler by name
(`cpu.semihosting …`) to pass the test address in and read the result back. Most
platforms name the CPU `cpu`; SMP platforms usually use `cpu0`.

### Debugging

`--debug` holds the guest at its reset vector and `--gdb <PORT>` says where the
stub is served, so a debugger can attach and step through the test. They read
`EMBEDDED_TEST_DEBUG` and `EMBEDDED_TEST_GDB`, which is how an editor switches
debugging on without a second runner configuration:

```bash
EMBEDDED_TEST_DEBUG=true EMBEDDED_TEST_GDB=3333 \
    cargo test --test smoke -- --exact tests::arithmetic_holds
```

The two are refused apart: a port with nothing to hold for it serves a stub
nobody connects to, and a debug run without one has nowhere to serve.

Each test is a separate run of the binary, so a debug run takes exactly one test
and refuses any other number. `--wall-timeout` does not apply. `--timeout` still
does, and costs nothing to sit at a breakpoint: virtual time stops while the
guest is halted, so only instructions the guest actually executes spend the
budget. The [examples](examples/) ship a CodeLLDB `launch.json`.

## Platform description

The board needs a CPU, memory, and the semihosting handler:

```
cpu: CPU.CortexM @ sysbus
    cpuType: "cortex-m3"
    nvic: nvic

semihosting: CPU.SemihostingHandler @ cpu
```

> [!WARNING]
> Renode starts the CPU at its architectural reset address, not at the ELF entry
> point, so the vector table must be linked there and backed by memory.
> Otherwise the CPU runs from unmapped memory and Renode grows until it reports
> `Out of memory`.

## Protocol

![Protocol](resources/img/protocol/protocol.svg)

## Examples

- [cortex-m](examples/cortex-m/)
- [aarch32](examples/aarch32/)

## Usage alongside hardware

```toml
# .cargo/config.toml
[target.thumbv7m-none-eabi]
runner = "probe-rs run --chip STM32F103RBTx"
```

```bash
cargo test --config \
  "target.thumbv7m-none-eabi.runner='embedded-test-renode-runner \
  --platform cortex-m.repl'"
```

## Licence

MIT OR Apache-2.0.
