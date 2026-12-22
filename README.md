# SigmaOS-audacity

> Audacity audio editor integration for SigmaOS

Integration layer for Audacity on SigmaOS: plugin/preset path management,
launch/status helpers, and resource discovery for the audio editor.

## Details

- **Kind:** binary + library (`SigmaOS-audacity`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-audacity <launch|status|version|plugins|presets|exists|config> [name]
sigmaos-audacity --help
```

Reports `plugin_path`, `preset_path`, and per-resource `found`/`missing`
state for the configured Audacity install.

## See Also

- [SigmaOS-ffmpeg](https://github.com/AaryanSinghChauhan09/SigmaOS-ffmpeg)
- [SigmaOS-audio](https://github.com/AaryanSinghChauhan09/SigmaOS-audio)
