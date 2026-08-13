mod util;

use axum::http::StatusCode;
use axum::{Router, routing::post};
use clap::Parser;
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};
use tracing::{info, level_filters::LevelFilter, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use util::signal::shutdown_signal;
use util::state::AppState;

use util::Args;
use util::playback::{get_output_stream, list_host_devices};

use anyhow::{Context, Result};
use util::handler::update;

const DEFAULT_LOG_LEVEL: LevelFilter = if cfg!(debug_assertions) {
    LevelFilter::DEBUG
} else {
    LevelFilter::INFO
};

fn find_wav_files(sounds_dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(sounds_dir)
        .with_context(|| format!("failed to read sounds directory: {}", sounds_dir.display()))?;
    let mut wav_files = Vec::new();

    for entry in entries {
        let entry = entry
            .with_context(|| format!("failed to read an entry in {}", sounds_dir.display()))?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("wav"))
        {
            wav_files.push(path);
        }
    }

    wav_files.sort_by(|left, right| {
        let left_name = left.file_name().unwrap_or_default().to_string_lossy();
        let right_name = right.file_name().unwrap_or_default().to_string_lossy();
        left_name
            .to_lowercase()
            .cmp(&right_name.to_lowercase())
            .then_with(|| left_name.cmp(&right_name))
    });
    Ok(wav_files)
}

fn find_sounds_directory() -> Result<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        candidates.extend(
            exe_dir
                .ancestors()
                .map(|directory| directory.join("sounds")),
        );
    }
    if let Ok(current_dir) = env::current_dir() {
        candidates.push(current_dir.join("sounds"));
    }

    candidates
        .into_iter()
        .find(|path| path.is_dir())
        .with_context(
            || "sounds directory was not found near the executable or in the current directory",
        )
}

fn resolve_audio_path(requested: Option<PathBuf>) -> Result<(PathBuf, usize)> {
    if let Some(path) = requested {
        return path
            .canonicalize()
            .map(|path| (path, 1))
            .with_context(|| format!("C4 audio file does not exist: {}", path.display()));
    }

    let sounds_dir = find_sounds_directory()?;
    let wav_files = find_wav_files(&sounds_dir)?;
    let count = wav_files.len();
    let selected = wav_files.into_iter().next().with_context(|| {
        format!(
            "no WAV audio was found in {}; place one WAV file directly in the sounds directory",
            sounds_dir.display()
        )
    })?;
    let selected = selected
        .canonicalize()
        .with_context(|| format!("failed to resolve WAV path: {}", selected.display()))?;
    Ok((selected, count))
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(
            EnvFilter::builder()
                .with_default_directive(DEFAULT_LOG_LEVEL.into())
                .from_env_lossy(),
        )
        .with(tracing_subscriber::fmt::layer().without_time())
        .init();

    let args = Args::parse();

    if args.list_devices {
        list_host_devices()?;
        return Ok(());
    }

    if !(0.0..=1.0).contains(&args.volume) {
        anyhow::bail!("volume must be between 0.0 and 1.0");
    }

    let (audio_path, discovered_wav_count) = resolve_audio_path(args.c4_audio.clone())?;
    if args.c4_audio.is_none() && discovered_wav_count > 1 {
        warn!(
            "found {discovered_wav_count} WAV files in sounds; using the first sorted file: {}",
            audio_path.display()
        );
    } else {
        info!("using C4 audio: {}", audio_path.display());
    }

    // initialize the specified audio device
    let output_stream = get_output_stream(&args.device).context("failed to get output stream")?;

    let app_state = Arc::new(AppState {
        c4: tokio::sync::Mutex::new(Default::default()),
        stream_handle: output_stream,
        args,
        audio_path,
    });

    let app = Router::new()
        .route("/", post(update))
        .with_state(app_state)
        .layer((
            TraceLayer::new_for_http(),
            // Graceful shutdown will wait for outstanding requests to complete. Add a timeout so
            // requests don't hang forever.
            TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(10)),
        ));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::find_wav_files;
    use std::{fs, path::PathBuf};

    fn test_directory(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "cskillconfirm-c4-audio-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn finds_one_arbitrarily_named_wav() {
        let dir = test_directory("one");
        fs::write(dir.join("alice countdown.wav"), []).unwrap();
        fs::write(dir.join("ignored.mp3"), []).unwrap();

        let files = find_wav_files(&dir).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file_name().unwrap(), "alice countdown.wav");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn accepts_uppercase_extension_and_unicode_name() {
        let dir = test_directory("unicode");
        fs::write(dir.join("凯伊 C4.WAV"), []).unwrap();

        let files = find_wav_files(&dir).unwrap();
        assert_eq!(files[0].file_name().unwrap(), "凯伊 C4.WAV");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_directory_returns_no_files() {
        let dir = test_directory("empty");
        assert!(find_wav_files(&dir).unwrap().is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn multiple_files_are_sorted_deterministically_without_recursing() {
        let dir = test_directory("multiple");
        fs::write(dir.join("b.wav"), []).unwrap();
        fs::write(dir.join("a.wav"), []).unwrap();
        fs::create_dir(dir.join("nested")).unwrap();
        fs::write(dir.join("nested").join("0.wav"), []).unwrap();

        let files = find_wav_files(&dir).unwrap();
        let names: Vec<_> = files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy())
            .collect();
        assert_eq!(names, ["a.wav", "b.wav"]);
        fs::remove_dir_all(dir).unwrap();
    }
}
