use crate::config::Config;
use crate::sorter::{log_info, process_file};
use anyhow::{Context, Result};
use notify::event::ModifyKind;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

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

    // Debounce map: cegah file yang sama diproses/di-log berkali-kali dalam waktu singkat
    let mut last_seen: HashMap<PathBuf, Instant> = HashMap::new();
    let debounce_window = Duration::from_secs(2);

    for res in rx {
        match res {
            Ok(event) => {
                if !matches!(
                    event.kind,
                    EventKind::Create(_)
                        | EventKind::Modify(ModifyKind::Name(_))
                        | EventKind::Modify(ModifyKind::Data(_))
                ) {
                    continue;
                }

                for path in event.paths {
                    // Hanya tangani file langsung di dalam target_dir (non-recursive)
                    if path.parent() != Some(target_dir) {
                        continue;
                    }
                    if !path.is_file() {
                        continue;
                    }

                    let now = Instant::now();
                    if let Some(prev) = last_seen.get(&path) {
                        if now.duration_since(*prev) < debounce_window {
                            continue;
                        }
                    }
                    last_seen.insert(path.clone(), now);

                    // Bersihkan cache map sesekali biar nggak numpuk di RAM
                    if last_seen.len() > 200 {
                        last_seen.retain(|_, t| now.duration_since(*t) < debounce_window);
                    }

                    if let Some(ext) = path.extension().map(|e| e.to_string_lossy().to_string()) {
                        if config.is_ignored_extension(&ext) {
                            if let Some(name) = path.file_name() {
                                log_info(&format!("Ignored: {}", name.to_string_lossy()));
                            }
                            continue;
                        }
                    }

                    // Jeda singkat agar OS / browser melepas lock file
                    thread::sleep(Duration::from_millis(250));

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