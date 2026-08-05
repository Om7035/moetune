# moetune Architecture & Contribution Guide

**For agentic workers:** Read this first. The rules below ensure quality and consistency across the codebase.

## Project Invariants

- **Synchronous, one-shot CLI only.** No `tokio`, no `async`, no background services, no daemons.
- **No engine modifications.** We generate configs for llama.cpp/Colibrì, we never touch their source.
- **Measurements over estimates.** Every number must be measured from actual hardware, with variance reporting.
- **Single binary, no dependencies beyond essentials.** We ship prebuilt binaries; every dep is overhead.

## Architecture

```
src/
├── main.rs              # CLI dispatch to subcommands
├── cli.rs              # Clap argument parsing
├── hardware/
│   ├── probe.rs        # Orchestrator: runs all measurements
│   ├── cpu.rs          # CPU topology via sysinfo
│   ├── memory.rs       # RAM bandwidth triad benchmark
│   ├── disk.rs         # NVMe IOPS via O_DIRECT/FILE_FLAG_NO_BUFFERING
│   └── gpu.rs          # GPU VRAM detection (nvidia-smi, Apple Silicon)
├── rules/
│   ├── engine.rs       # Hardware → rule matching (will be replaced by solver)
│   └── embedded_rules.rs  # Default rule set (JSON string)
├── generate/
│   ├── config_builder.rs  # Map rule to env vars + CLI flags
│   ├── docker.rs       # Docker Compose template rendering
│   └── shell.rs        # Shell script template rendering
└── validate/
    └── runner.rs       # Spawn engine binary and measure TTFT
```

## Code Standards

| Requirement | Rule | Why |
|---|---|---|
| No `.unwrap()` in user paths | Use `?` + `anyhow::Result` | Graceful error messages |
| All `unsafe` blocks | Must have `// SAFETY:` comment | Prevents soundness bugs |
| Measurements | Must report variance or refuse | Credibility: signal the noise level |
| Platform-specific code | `#[cfg(target_os = "...")]` everywhere | No Windows crates leak to macOS |
| New functions | `#[inline(never)]` for benchmarks, `black_box()` for perf | Prevent compiler optimizations from hiding real numbers |
| Dependencies | Justify every one; prefer stdlib | Build speed and prebuilt binary size matter |

## Adding a Feature

**Before coding, ask:** Does this exist in stdlib? Is there an already-installed crate that does this? Can we do it in < 20 lines?

Example: Adding a new GPU vendor → edit `src/hardware/gpu.rs`, add a detection function, handle its VRAM in `probe_gpu()`.

Example: Adding an engine → edit `src/generate/config_builder.rs` to handle the new `--engine` value, emit correct flags.

**Never:**
- Add a feature flag unless it's optional at runtime (most things aren't in a one-shot tool)
- Speculative abstractions ("we might want to support X someday")
- Boilerplate "for later"

## Testing

No test framework installed. For non-trivial changes:

- **Benchmarks:** Run `moetune profile` 3–5 times, paste the output in your PR description
- **Measurement precision:** If you touch disk.rs, memory.rs, etc., show variance across runs
- **Cross-platform:** If OS-specific, test on at least one other OS (use CI)

## Measurement Methodology

The differentiator is that we measure. Every number must:

1. **Be honest about what it measures.** Cached vs. uncached, Q1T1 vs. QD32, etc.
2. **Report variance.** A number without variance is an opinion.
3. **Refuse unreliable results.** If CV > 50%, return 0 (not a guess).
4. **Document the limitation.** If we can't measure something accurately, say so.

## Key Functions

| Function | Responsibility | Note |
|---|---|---|
| `probe_hardware()` | Run all benchmarks, return HardwareProfile | Cleanup temp files after |
| `benchmark_bandwidth_mbps()` | Memory triad, 5 runs, return median | Refuse if CV > 50% |
| `benchmark_random_read_iops()` | NVMe Q1T1, 5 runs, report CV | File must be > SSD cache |
| `benchmark_sequential_read_mbps()` | Cached sequential (useful for load time) | Not O_DIRECT |
| `match_rule()` | Hardware → rule lookup (temporary) | Will be replaced by solver |
| `build_config()` | Rule → environment variables + flags | FUTURE: read GGUF metadata |

## Known Limitations & Future Work

- **Rules are hardcoded.** Will be replaced by a solver (`--n-cpu-moe`, `-ngl` computed, not looked up).
- **No model metadata.** `generate` doesn't read the GGUF file. FUTURE: parse param count, quants, layers.
- **No Q1T1 queue depth awareness.** IOPS methodology is good for latency, weak for fault throughput.
- **Windows batch scripts not generated.** `run.sh` on Windows will fail (bash paths). FUTURE: emit `run.ps1`.
- **Sequential read cached.** Not O_DIRECT. Useful for cold-load time, not mmap faults.

## Commit Message Style

```
<type>(<scope>): <description>

- Bullet 1
- Bullet 2

BREAKING: (if applicable)
```

Types: `fix`, `feat`, `refactor`, `docs`, `test`, `perf`, `chore`.
Scopes: `benchmark`, `cli`, `gpu`, `disk`, `generate`, `rules`, etc.

Example:
```
fix(disk): reduce IOPS variance with multi-run median

- Run 5 iterations instead of 1; return median
- Compute coefficient of variation; refuse if CV > 50%
- Increase warm-up to 200 ops
```

## When to Seek Feedback

Open an issue or discussion:
- Design changes (arch, measurements, rule model)
- Performance regression (slower profiling)
- Platform support gaps
- Feature requests that don't fit the one-shot CLI model

## Tools

- `cargo build --release` → produces prebuilt binary
- `cargo check` → fast compile check
- `cargo clippy` → linting (configured in Cargo.toml)
- `moetune profile --json` → test your changes
