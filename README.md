# moetune

**Hardware autotuner for local MoE models — stop guessing config, start measuring your disk.**

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2021-orange.svg)](Cargo.toml)
[![CI](https://github.com/Om7035/moetune/actions/workflows/ci.yml/badge.svg)](https://github.com/Om7035/moetune/actions/workflows/ci.yml)
[![Platform](https://img.shields.io/badge/platform-linux%20%7C%20windows%20%7C%20macos-lightgrey.svg)](#)

Running a 70B+ MoE model (Colibrì, llama.cpp) locally means guessing thread counts, KV-cache size, and expert-prefetch settings — get it wrong and you OOM crash or thrash your disk. `moetune` profiles your **actual** hardware in under 5 seconds — including true NVMe random-read IOPS, bypassing the OS page cache — and hands you a ready-to-run `run.sh` / `docker-compose.yml` tuned to what your machine can really do.

🧪 **Brand new — try it on your hardware and open an issue for anything that looks wrong.**

---

## Why this exists

Every guide for running a 70B+ MoE model locally tells you to pick thread counts, KV-cache size, and expert-prefetch settings by hand — usually by copying someone else's config and hoping your machine is similar enough. It usually isn't. Two failure modes show up constantly:

- **OOM crashes** — the config assumes more RAM/VRAM than you actually have, so the process dies mid-load
- **Disk thrashing** — the config assumes your NVMe can service prefetch/paging fast enough, but the number people plug in is usually from a marketing spec sheet or a `dd` benchmark that measured RAM-speed cached reads, not real random I/O

Both come from the same root cause: **nobody actually measured the machine.** `moetune` exists to remove the guessing — it probes your real, physical hardware (not what the OS reports as available, and not what the SSD's box says) in under 5 seconds, and generates the exact config your machine can actually run without falling over.

## What is this?

`moetune` is a synchronous, single-pass Rust CLI. It runs once, probes your CPU/RAM/disk/GPU, matches the result against a rule set, and prints a config — no daemon, no background service, no runtime engine modifications.

- **Real disk numbers, not cached ones** — uses `O_DIRECT` (Linux) / `FILE_FLAG_NO_BUFFERING` (Windows) to measure true 4K random-read IOPS, not RAM-speed reads served by the page cache
- **Apple Silicon aware** — treats unified memory as both RAM and VRAM automatically
- **Zero engine coupling** — only emits environment variables and CLI flags; never touches Colibrì or llama.cpp source

## Install

**Download a prebuilt binary** — no Rust toolchain, no compiling. Grab the one for your OS from the [latest release](https://github.com/Om7035/moetune/releases/latest), unpack it, and run:

| Platform | File |
|---|---|
| Linux (x86_64) | `moetune-x86_64-linux.tar.gz` |
| macOS (Apple Silicon) | `moetune-aarch64-macos.tar.gz` |
| macOS (Intel) | `moetune-x86_64-macos.tar.gz` |
| Windows (x86_64) | `moetune-x86_64-windows.zip` |

<details>
<summary>Build from source (for contributors)</summary>

Requires a [Rust toolchain](https://rustup.rs). This is only needed if you're modifying moetune — end users should use a prebuilt binary above.

```bash
git clone https://github.com/Om7035/moetune
cd moetune
cargo build --release   # binary lands in target/release/
```
</details>

## Quick Start

```bash
moetune profile
moetune generate --engine colibri --model-path /path/to/model.gguf
```

That's it — `run.sh` and `docker-compose.yml` land in your output directory, tuned to your measured hardware.

## Example Output

```
$ moetune profile

  OS:      linux (x86_64)
  CPU:     16 cores — AMD Ryzen 9 7950X
  RAM:     64 GB @ 42,100 MB/s bandwidth

  Disk (O_DIRECT, page cache bypassed):
    Random 4K read:   187,400 IOPS
    Sequential read:  6,850 MB/s

  GPU:     NVIDIA RTX 4090 — 24,564 MB VRAM

  → Matched rule: "Aggressive" (32GB+ RAM, 10k+ IOPS)
  → 8 parallel load threads, 4GB KV cache, expert prefetch enabled
```

The numbers above are illustrative — `moetune generate` writes these exact values into `run.sh`/`docker-compose.yml` as environment variables, not a guess.

## Key Features

- **Bypasses the page cache** — 4K Q1T1 random reads via `O_DIRECT`/`FILE_FLAG_NO_BUFFERING`, so the IOPS number is your NVMe, not your RAM
- **Sub-5-second profiling** — synchronous, no async runtime, no daemon to babysit
- **Matches hardware to a rule set** — picks conservative, balanced, or aggressive KV-cache/thread settings based on measured RAM + disk + VRAM
- **Generates what you actually run** — `run.sh` and `docker-compose.yml`, not just a JSON report
- **Cross-platform by construction** — every OS-specific path is `#[cfg]`-gated; no Windows crate ever leaks into a macOS build
- **Opt-in telemetry only** — `moetune share` anonymizes and uploads your profile to improve community rules; nothing leaves your machine otherwise

## Architecture

```mermaid
graph TD
    A[moetune CLI] --> B[Hardware Probe]
    B --> C[CPU / RAM / Disk / GPU]
    A --> D[Rule Engine]
    D --> E[Embedded Rule Set]
    A --> F[Config Generator]
    F --> G[run.sh]
    F --> H[docker-compose.yml]
```

## Commands

| Command | Does |
|---|---|
| `moetune profile [--json]` | Print measured hardware profile |
| `moetune generate --engine <colibri\|llamacpp> --model-path <path>` | Probe + emit tuned `run.sh`/`docker-compose.yml` |
| `moetune test --config-path <dir>` | Run a 50-token validation pass on the generated config |
| `moetune share` | Opt-in: upload an anonymized profile to improve community rules |

## Claude Code / AI Agent Integration

`moetune`'s CLI output is scriptable and machine-parseable (`--json` on `profile`), so an agent can probe hardware and generate a config without any interactive step:

```bash
moetune profile --json | jq '.ram_gb, .disk_random_read_iops'
```

## Contributing

PRs welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for the dev setup.

## Community & Support

- **GitHub Issues** — bugs only
- **GitHub Discussions** — feature requests, questions

## License

[MIT](LICENSE)
