use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(
    version,
    about = "Play an audio file once when CS2 GSI reports that the C4 is planted"
)]
pub struct Args {
    /// select output device
    #[arg(short, long, default_value = "default")]
    pub device: String,
    /// list all available audio devices
    #[arg(short, long, default_value = "false")]
    pub list_devices: bool,
    /// Audio file to play (default: sounds/bbkb/bbkb.wav, resolved near the executable)
    #[arg(long, value_name = "PATH")]
    pub c4_audio: Option<PathBuf>,
    /// Playback volume (0.0 = silent, 1.0 = full volume)
    #[arg(short, long, default_value = "1.0")]
    pub volume: f32,
}
