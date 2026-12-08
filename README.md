# embedded-test-runner

[![CI](https://img.shields.io/github/actions/workflow/status/jj-libre/embedded-test-runner/ci.yml?branch=main&label=CI)](https://github.com/jj-libre/embedded-test-runner/actions/workflows/ci.yml)
[![coverage](https://codecov.io/gh/jj-libre/embedded-test-runner/graph/badge.svg)](https://app.codecov.io/gh/jj-libre/embedded-test-runner)
[![licence](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#licence)

Cargo runners that execute [`embedded-test`](https://github.com/probe-rs/embedded-test)
suites without a probe.

![Overview](resources/img/overview/overview.svg)

## Crates

### Runners

| Crate | | |
|---|---|---|
| [`embedded-test-qemu-runner`](embedded-test-qemu-runner/) | Runs tests under [QEMU](https://www.qemu.org) | [![crates.io](https://img.shields.io/crates/v/embedded-test-qemu-runner.svg)](https://crates.io/crates/embedded-test-qemu-runner) |
| [`embedded-test-renode-runner`](embedded-test-renode-runner/) | Runs tests under [Renode](https://renode.io) | [![crates.io](https://img.shields.io/crates/v/embedded-test-renode-runner.svg)](https://crates.io/crates/embedded-test-renode-runner) |
| [`embedded-test-host-runner`](embedded-test-host-runner/) | Runs tests as native host processes | [![crates.io](https://img.shields.io/crates/v/embedded-test-host-runner.svg)](https://crates.io/crates/embedded-test-host-runner) |

### Internal

| Crate | | |
|---|---|---|
| [`embedded-test-runner-core`](embedded-test-runner-core/) | Shared library the runners are built on | [![crates.io](https://img.shields.io/crates/v/embedded-test-runner-core.svg)](https://crates.io/crates/embedded-test-runner-core) [![docs.rs](https://docs.rs/embedded-test-runner-core/badge.svg)](https://docs.rs/embedded-test-runner-core) |

### Utils

| Crate | |
|---|---|
| [`xtask`](xtask/) | Repository tasks |
| [`test-util`](test-util/) | Testing utilities |

## Development

```bash
cargo test                   # host tests
cargo xtask examples test    # every example through its runner
cargo xtask examples sync    # rewrite what the examples of a venue share
```

## Licence

MIT OR Apache-2.0.
