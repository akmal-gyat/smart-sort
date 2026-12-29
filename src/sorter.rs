use crate::config::Config;
use anyhow::{Context, Result};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};

pub fn timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn log_info(message: &str) {
    println!("[{}] {}", timestamp(), message);
}

pub fn determine_destination_folder(
    file_name: &str,
    extension: Option<&str>,
    config: &Config,
) -> Option<String> {
    let lower_name = file_name.to_ascii_lowercase();

    for rule in &config.keyword_rules {
        if rule
            .keywords
            .iter()
            .any(|kw| lower_name.contains(&kw.to_ascii_lowercase()))
        {
            return Some(rule.folder.clone());
        }
    }

    if let Some(ext) = extension {
        let lower_ext = ext.to_ascii_lowercase();
        for (folder, exts) in &config.extension_rules {
            if exts.iter().any(|e| e.to_ascii_lowercase() == lower_ext) {
                return Some(folder.clone());
            }
        }
    }

    None
}

pub fn resolve_collision(dest_dir: &Path, file_name: &str) -> PathBuf {
    let candidate = dest_dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(file_name);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| file_name.to_string());
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_string());

    let mut counter = 1u64;
    loop {
        let new_name = match &ext {
            Some(e) => format!("{stem}({counter}).{e}"),
            None => format!("{stem}({counter})"),
        };
        let next_candidate = dest_dir.join(new_name);
        if !next_candidate.exists() {
            return next_candidate;
        }
        counter += 1;
    }
}

pub fn process_file(path: &Path, target_dir: &Path, config: &Config, dry_run: bool) -> bool {
    if !path.exists() || !path.is_file() {
        return false;
    }

    let Some(file_name_os) = path.file_name() else {
        return false;
    };
    let file_name = file_name_os.to_string_lossy().to_string();

    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_string());

    if let Some(ref e) = ext
        && config.is_ignored_extension(e)
    {
        log_info(&format!("Ignored: {file_name}"));
        return false;
    }

    let Some(folder) = determine_destination_folder(&file_name, ext.as_deref(), config) else {
        return false;
    };

    let dest_dir = target_dir.join(&folder);
    let dest_path = resolve_collision(&dest_dir, &file_name);
    let dest_file_name = dest_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| file_name.clone());
    let relative_dest = Path::new(&folder).join(&dest_file_name);

    if dry_run {
        log_info(&format!(
            "[DRY-RUN] Would move: {file_name} -> {}",
            relative_dest.display()
        ));
        return true;
    }

    if let Err(err) = fs::create_dir_all(&dest_dir) {
        log_info(&format!(
            "Error creating folder {}: {err}",
            dest_dir.display()
        ));
        return false;
    }

    match fs::rename(path, &dest_path) {
        Ok(()) => {
            log_info(&format!(
                "Moved: {file_name} -> {}",
                relative_dest.display()
            ));
            true
        }
        Err(err) => {
            log_info(&format!("Error moving {file_name}: {err}"));
            false
        }
    }
}

pub fn sort_existing(target_dir: &Path, config: &Config, dry_run: bool) -> Result<usize> {
    let entries = fs::read_dir(target_dir)
        .with_context(|| format!("Gagal membaca direktori target: {}", target_dir.display()))?;

    let mut moved_count = 0usize;
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                log_info(&format!("Error reading directory entry: {err}"));
                continue;
            }
        };
        let path = entry.path();
        if path.is_file() && process_file(&path, target_dir, config, dry_run) {
            moved_count += 1;
        }
    }

    Ok(moved_count)
}
