use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordRule {
    pub keywords: Vec<String>,
    pub folder: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub ignore_extensions: Vec<String>,
    pub keyword_rules: Vec<KeywordRule>,
    pub extension_rules: BTreeMap<String, Vec<String>>,
}

impl Default for Config {
    fn default() -> Self {
        let mut extension_rules = BTreeMap::new();
        extension_rules.insert(
            "Dokumen".to_string(),
            vec![
                "pdf", "docx", "doc", "txt", "xlsx", "pptx", "csv", "md",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );
        extension_rules.insert(
            "Gambar".to_string(),
            vec!["jpg", "jpeg", "png", "gif", "webp", "svg", "ico"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        extension_rules.insert(
            "Video".to_string(),
            vec!["mp4", "mkv", "avi", "mov", "webm"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        extension_rules.insert(
            "Audio".to_string(),
            vec!["mp3", "wav", "flac", "m4a", "ogg"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        extension_rules.insert(
            "Arsip".to_string(),
            vec!["zip", "rar", "7z", "tar", "gz"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        extension_rules.insert(
            "Installer".to_string(),
            vec!["exe", "msi", "apk", "iso"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        extension_rules.insert(
            "Kode".to_string(),
            vec!["rs", "py", "js", "ts", "html", "css", "json", "sql"]
                .into_iter()
                .map(String::from)
                .collect(),
        );

        Self {
            ignore_extensions: vec!["crdownload", "part", "tmp", "opdownload"]
                .into_iter()
                .map(String::from)
                .collect(),
            keyword_rules: vec![KeywordRule {
                keywords: vec!["invoice", "kwitansi"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                folder: "Keuangan".to_string(),
            }],
            extension_rules,
        }
    }
}

impl Config {
    pub fn load_or_create(path: &Path) -> Result<Self> {
        if path.exists() {
            let content = fs::read_to_string(path)
                .with_context(|| format!("Gagal membaca file config: {}", path.display()))?;
            let config: Self = toml::from_str(&content)
                .with_context(|| format!("Gagal parsing file config TOML: {}", path.display()))?;
            Ok(config)
        } else {
            let config = Self::default();
            config.save(path)?;
            Ok(config)
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).with_context(|| {
                format!("Gagal membuat direktori config: {}", parent.display())
            })?;
        }
        let toml_str =
            toml::to_string_pretty(self).context("Gagal serialize config default ke TOML")?;
        fs::write(path, toml_str)
            .with_context(|| format!("Gagal menulis file config: {}", path.display()))?;
        Ok(())
    }

    pub fn is_ignored_extension(&self, ext: &str) -> bool {
        let lower = ext.to_ascii_lowercase();
        self.ignore_extensions
            .iter()
            .any(|ignored| ignored.to_ascii_lowercase() == lower)
    }
}
