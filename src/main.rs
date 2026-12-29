mod config;
mod sorter;
mod watcher;

use anyhow::{Context, Result};
use clap::Parser;
use config::Config;
use directories::UserDirs;
use sorter::log_info;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "smart-sort",
    version,
    about = "CLI & Real-Time File Organization Daemon untuk merapikan folder Downloads"
)]
struct Args {
    /// Folder target yang dipantau (default: folder Downloads user)
    #[arg(short, long, value_name = "DIR")]
    path: Option<PathBuf>,

    /// Rapikan semua file yang sudah ada saat ini lalu keluar
    #[arg(long)]
    once: bool,

    /// Simulasikan perpindahan tanpa memindahkan file
    #[arg(long)]
    dry_run: bool,

    /// Path file konfigurasi TOML (default: config.toml di folder aplikasi)
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,
}

fn default_downloads_dir() -> Result<PathBuf> {
    let user_dirs =
        UserDirs::new().context("Gagal mendeteksi direktori user pada sistem ini")?;
    user_dirs
        .download_dir()
        .map(PathBuf::from)
        .context("Folder Downloads default tidak ditemukan; gunakan opsi --path <DIR>")
}

fn default_config_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.join("config.toml")))
        .unwrap_or_else(|| PathBuf::from("config.toml"))
}

fn main() -> Result<()> {
    let args = Args::parse();

    let target_dir = match args.path {
        Some(p) => p,
        None => default_downloads_dir()?,
    };

    if !target_dir.exists() || !target_dir.is_dir() {
        anyhow::bail!(
            "Folder target tidak ditemukan atau bukan direktori: {}",
            target_dir.display()
        );
    }

    let config_path = args.config.unwrap_or_else(default_config_path);
    let config_existed = config_path.exists();
    let config = Config::load_or_create(&config_path)?;
    if !config_existed {
        log_info(&format!(
            "Generated default config: {}",
            config_path.display()
        ));
    }

    if args.once {
        let count = sorter::sort_existing(&target_dir, &config, args.dry_run)?;
        if args.dry_run {
            log_info(&format!("[DRY-RUN] Total file yang akan dipindahkan: {count}"));
        } else {
            log_info(&format!("Selesai. Total file dipindahkan: {count}"));
        }
    } else {
        watcher::watch_directory(&target_dir, &config, args.dry_run)?;
    }

    Ok(())
}
