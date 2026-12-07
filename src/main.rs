//! SigmaOS-audacity — Audacity config/plugin/preset CLI.
//!
//! Commands:
//!   plugins [dir]      List plugins under the plugin dir (or [dir])
//!   presets [dir]      List presets under the preset dir (or [dir])
//!   config             Show resolved paths
//!   doctor             Check audacity installation + dirs

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_audacity as audacity;

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-audacity <command> [dir]\n\
         commands:\n\
         \x20 plugins [dir]\n\
         \x20 presets [dir]\n\
         \x20 config\n\
         \x20 doctor"
    );
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let cfg = audacity::AudacityConfig::new();

    match cmd.as_str() {
        "plugins" => {
            let dir = args.get(1).map(PathBuf::from).unwrap_or(cfg.plugin_path);
            let plugins = audacity::scan_plugins(&dir);
            if plugins.is_empty() {
                println!("no plugins found in {}", dir.display());
            }
            for p in &plugins {
                println!("{:<6} {:>10} {}", p.format, p.size, p.path.display());
            }
            println!("{} plugin(s)", plugins.len());
            ExitCode::SUCCESS
        }
        "presets" => {
            let dir = args.get(1).map(PathBuf::from).unwrap_or(cfg.preset_path);
            let presets = audacity::scan_presets(&dir);
            if presets.is_empty() {
                println!("no presets found in {}", dir.display());
            }
            for p in &presets {
                println!("{}", p.path.display());
            }
            println!("{} preset(s)", presets.len());
            ExitCode::SUCCESS
        }
        "config" => {
            println!("plugin_path: {}", cfg.plugin_path.display());
            println!("preset_path: {}", cfg.preset_path.display());
            ExitCode::SUCCESS
        }
        "doctor" => {
            let mut ok = true;
            println!(
                "audacity binary: {}",
                if audacity::is_audacity_installed() {
                    "found"
                } else {
                    ok = false;
                    "NOT FOUND"
                }
            );
            for (label, path) in [
                ("plugin_path", &cfg.plugin_path),
                ("preset_path", &cfg.preset_path),
            ] {
                let exists = path.exists();
                if !exists {
                    ok = false;
                }
                println!(
                    "{label}: {} ({})",
                    path.display(),
                    if exists { "exists" } else { "missing" }
                );
            }
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => usage(),
    }
}
