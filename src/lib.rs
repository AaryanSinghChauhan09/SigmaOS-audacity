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
