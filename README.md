# mid (Blood)

Creating a Machine ID hash — rewritten in [Blood](https://github.com/anomalyco/blood).

This branch contains a pure Blood port of the [`mid`](https://github.com/doroved/mid) crate (`v5.2.0`):
- **Zero external dependencies** (uses only Blood's standard library: `std.crypto.hmac_sha256`, `std.enc`, `std.json`, `std.sys`).
- **1-to-1 platform parity** with Rust `mid`: direct Win32 `GetSystemFirmwareTable('RSMB', ...)` SMBIOS reading on Windows (no PowerShell/WMI subprocesses), filesystem reads on Linux, and `system_profiler`/`sysctl` on macOS.
- **Byte-for-byte identical** HMAC-SHA256 Machine ID hashes compared to the Rust implementation on `main`.

> For the Rust crate (`crates.io/crates/mid`), see the [`main`](https://github.com/doroved/mid/tree/main) branch.

## Supported Platforms

- [x] macOS (`system_profiler`, `sysctl`, `whoami`, `defaults` + `AdditionalData`)
- [x] Linux (`/etc/machine-id`, `/var/lib/dbus/machine-id`, `/sys/class/dmi/id/product_uuid`)
- [x] Windows (direct Win32 `GetSystemFirmwareTable('RSMB', 0, ...)` + pure-Blood SMBIOS parser for Types 1, 2, and 4 — zero shell processes spawned)
- [ ] iOS (available in the Rust `main` branch)

## Installation

Add `mid` to your Blood project directly from GitHub:

```bash
blood pkg add https://github.com/doroved/mid.git --branch blood --allow-ffi --caps Fs,Process,Stdio
```

This adds the dependency to your `package.blood` (your project does **not** need its own `ffi:` block):

```blood
Dep {
    name: "mid"
    source: .Git { url: "https://github.com/doroved/mid.git", branch: "blood" }
    caps: [.Fs, .Process, .Stdio]
    allow_ffi: true
}
```

## Quick Start (Development & Example CLI)

Requires [Blood](https://github.com/anomalyco/blood) (`v0.0.25+`).

```bash
# Run tests (10 unit & host integration tests)
blood test

# Type-check and lint
blood check && blood lint

# Run example CLI
blood run mid_example.main -- mySecretKey
blood run mid_example.main -- --hash mySecretKey
blood run mid_example.main -- --json mySecretKey

# Build release binary (smallest size)
blood build --release --opt z --lto full mid_example.main -o mid
```

## Library API

```blood
namespace app

pub fn example() needs { std.sys.Fs, std.sys.Process, std.sys.Stdio, mid.WinFirmwareSys } fails { mid.MidError, std.sys.IoError } {
    // Get HMAC-SHA256 hex hash
    let hash = mid.get("mySecretKey")?

    // Get structured MidData { key, result, hash } (derives std.Json)
    let info = mid.data("mySecretKey")?
    let json = std.json.encode(info)

    // Print key/result/hash to stdout
    mid.print_mid("mySecretKey")?

    // Additional device metadata on macOS (derives std.Json)
    if std.os.target() is .MacOs {
        let extra = mid.additional_data()?
        std.sys.Stdio.write_out("${std.json.encode(extra)}\n")?
    }
}
```

## Benchmarks: Blood vs Rust

Measured on **macOS arm64 (Apple M1 Pro)** comparing `mid` v5.2.0 in **Blood `v0.0.25`** against the equivalent **Rust** release example (`example/main.rs` with `--features serde,serde_json` — both computing `get`, `data`, `additional_data`, and JSON serialization).

### Binary Size

| Build | Size | Bytes | vs Blood (smallest) |
|---|---:|---:|---:|
| **Blood** (`blood build --release --opt z --lto full`) | **330 KB** | `337,758` | baseline |
| **Rust** (`opt-level="z"`, `lto=true`, `panic="abort"`, `strip=true`, `codegen-units=1`) | **346 KB** | `354,032` | +4.8% (+16 KB) |
| **Blood** (`blood build --release --opt z --lto thin`) | **346 KB** | `354,542` | +5.0% (+17 KB) |
| **Blood** (`blood build --release --opt s --lto full`) | **361 KB** | `370,078` | +9.6% (+32 KB) |
| **Rust** (`cargo build --release` + `strip`) | **436 KB** | `446,736` | +32.3% (+109 KB) |
| **Blood** (`blood build`, default release) | **541 KB** | `553,856` | +64.0% (+216 KB) |
| **Rust** (`cargo build --release`, default) | **549 KB** | `561,920` | +66.4% (+224 KB) |

### Cross-Platform Parity & Binary Size (GitHub Actions CI)

Verified on real `macos-latest`, `ubuntu-latest`, and `windows-latest` runners:

| Platform | Hash Parity | Rust (`--release`) | Blood (`--opt z --lto full`) |
|---|---|---:|---:|
| **macOS** (`macos-latest`, arm64) | **IDENTICAL** | `563,056` B (550 KB) | **`337,750` B (330 KB)** |
| **Linux** (`ubuntu-latest`, x86_64) | **IDENTICAL** | `524,648` B (512 KB) | **`174,016` B (170 KB)** |
| **Windows** (`windows-latest`, x86_64) | **IDENTICAL** | `185,856` B (182 KB) | **`169,472` B (165 KB)** |

### Key Takeaways

- **Out of the box** (default release flags), Blood (**541 KB**) and Rust (**549 KB**) produce nearly identical binary sizes, with Blood already stripped by default.
- **Size-optimized (`-Oz` + full LTO)**, Blood shrinks down to **330 KB**, beating the most aggressively size-optimized Rust build (**346 KB**) by **16 KB (−4.6%)** while including extra CLI flags (`--hash`, `--json`, `--smbios-hex`) and a pure-Blood SMBIOS binary parser.
- **Output parity**: Both binaries produce the exact same 64-character lowercase hex HMAC-SHA256 digest on identical hardware and secret key.
- **Dependencies**: Blood uses **0 external packages** (stdlib only), whereas the Rust build compiles 14 crates (`serde`, `serde_json`, `hmac-sha256`, `hex`, `syn`, `quote`, `proc-macro2`, etc.).

## License

Dual-licensed under [MIT](./LICENSE-MIT) or [Apache-2.0](./LICENSE-APACHE), matching the Rust `mid` repository.
