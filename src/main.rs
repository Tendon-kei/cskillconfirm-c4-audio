mod util;

use axum::http::StatusCode;
use axum::{Router, routing::post};
use clap::Parser;
use std::{env, path::PathBuf, sync::Arc, time::Duration};
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};
use tracing::level_filters::LevelFilter;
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

const DEFAULT_AUDIO_PATH: &str = "sounds/bbkb/bbkb.wav";

fn resolve_audio_path(requested: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = requested {
        return path
            .canonicalize()
            .with_context(|| format!("C4 audio file does not exist: {}", path.display()));
    }

    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        for directory in exe_dir.ancestors() {
            candidates.push(directory.join(DEFAULT_AUDIO_PATH));
        }
    }
    if let Ok(current_dir) = env::current_dir() {
        candidates.push(current_dir.join(DEFAULT_AUDIO_PATH));
    }

    candidates
        .into_iter()
        .find(|path| path.is_file())
        .and_then(|path| path.canonicalize().ok())
        .with_context(|| {
            format!(
                "default C4 audio '{DEFAULT_AUDIO_PATH}' was not found near the executable or current directory; use --c4-audio <PATH>"
            )
        })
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

    let audio_path = resolve_audio_path(args.c4_audio.clone())?;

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
