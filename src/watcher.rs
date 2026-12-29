use crate::config::Config;
use crate::sorter::{log_info, process_file};
use anyhow::{Context, Result};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn watch_directory(target_dir: &Path, config: &Config, dry_run: bool) -> Result<()> {
    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

    let mut watcher =
        notify::recommended_watcher(tx).context("Gagal membuat file watcher")?;

    watcher
        .watch(target_dir, RecursiveMode::NonRecursive)
        .with_context(|| format!("Gagal memantau folder: {}", target_dir.display()))?;

    let mode = if dry_run { " [DRY-RUN]" } else { "" };
    log_info(&format!(
        "Watching{mode}: {} (tekan Ctrl+C untuk berhenti)",
        target_dir.display()
    ));

    for res in rx {
        match res {
            Ok(event) => {
                if !matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_)) {
                    continue;
                }

                for path in event.paths {
                    // Ensure we only handle direct children of target_dir (non-recursive).
                    if path.parent() != Some(target_dir) {
                        continue;
                    }
                    if !path.is_file() {
                        continue;
                    }

                    if let Some(ext) = path.extension().map(|e| e.to_string_lossy().to_string())
                        && config.is_ignored_extension(&ext)
                    {
                        if let Some(name) = path.file_name() {
                            log_info(&format!("Ignored: {}", name.to_string_lossy()));
                        }
                        continue;
                    }

                    // Give OS / browser a moment to finish writing the file.
                    thread::sleep(Duration::from_secs(1));

                    if path.exists() && path.is_file() {
                        process_file(&path, target_dir, config, dry_run);
                    }
                }
            }
            Err(err) => {
                log_info(&format!("Watcher error: {err}"));
            }
        }
    }

    Ok(())
}
