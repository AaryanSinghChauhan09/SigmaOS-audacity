#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Audacity integration component
//!
//! Provides Audacity audio editor configuration and plugin management for SigmaOS.

use std::path::PathBuf;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Audacity configuration
#[derive(Debug, Clone)]
pub struct AudacityConfig {
    pub plugin_path: PathBuf,
    pub preset_path: PathBuf,
}

impl Default for AudacityConfig {
    fn default() -> Self {
        Self {
            plugin_path: PathBuf::from("/usr/share/audacity/plugins"),
            preset_path: home_dir().join(".audacity/presets"),
        }
    }
}

impl AudacityConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_plugin_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.plugin_path = path.into();
        self
    }
}

/// Check if Audacity is installed
pub fn is_audacity_installed() -> bool {
    std::process::Command::new("audacity")
        .arg("--version")
        .output()
        .is_ok()
}

/// A discovered audio plugin.
#[derive(Debug, Clone)]
pub struct PluginInfo {
    /// File or bundle path.
    pub path: PathBuf,
    /// Plugin format: `vst`, `vst3`, `lv2`, or `ladspa`.
    pub format: &'static str,
    /// File size in bytes (0 for bundles).
    pub size: u64,
}

/// A discovered preset file.
#[derive(Debug, Clone)]
pub struct PresetInfo {
    /// Preset file path.
    pub path: PathBuf,
    /// Preset name (file stem).
    pub name: String,
}

/// Classify a plugin path by extension/bundle layout.
fn classify_plugin(path: &std::path::Path) -> Option<&'static str> {
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    if name.ends_with(".vst3") || path.is_dir() && name.ends_with(".vst3") {
        return Some("vst3");
    }
    if name.ends_with(".lv2") || (path.is_dir() && name.ends_with(".so")) {
        // .so alone is ambiguous; callers pass plugin dirs only.
        return if name.ends_with(".lv2") {
            Some("lv2")
        } else {
            None
        };
    }
    if name.ends_with(".vst") || name.ends_with(".dll") {
        return Some("vst");
    }
    if name.ends_with(".so")
        && path
            .parent()
            .map(|p| p.ends_with("ladspa"))
            .unwrap_or(false)
    {
        return Some("ladspa");
    }
    None
}

/// Scan a directory (non-recursive) for plugins.
pub fn scan_plugins(dir: &std::path::Path) -> Vec<PluginInfo> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        let Some(format) = classify_plugin(&p) else {
            continue;
        };
        let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        out.push(PluginInfo {
            path: p,
            format,
            size,
        });
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// Scan a directory recursively for preset files (`.xml`, `.cfg`, `.aup`).
pub fn scan_presets(dir: &std::path::Path) -> Vec<PresetInfo> {
    let mut out = Vec::new();
    scan_presets_inner(dir, &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

fn scan_presets_inner(dir: &std::path::Path, out: &mut Vec<PresetInfo>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            scan_presets_inner(&p, out);
        } else if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
            if matches!(ext, "xml" | "cfg" | "aup") {
                out.push(PresetInfo {
                    name: p
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    path: p,
                });
            }
        }
    }
}

/// Discover plugin/preset locations from the config.
pub fn discover(config: &AudacityConfig) -> (Vec<PluginInfo>, Vec<PresetInfo>) {
    (
        scan_plugins(&config.plugin_path),
        scan_presets(&config.preset_path),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audacity_config_default() {
        let config = AudacityConfig::new();
        assert_eq!(
            config.plugin_path,
            PathBuf::from("/usr/share/audacity/plugins")
        );
    }
}
