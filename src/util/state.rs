use std::path::PathBuf;

use rodio::{OutputStream, Sink};
use tokio::sync::Mutex;

use super::Args;

#[derive(Default)]
pub struct C4State {
    pub sink: Option<Sink>,
    pub planted_this_round: bool,
    pub map_name: Option<String>,
    pub round_number: Option<u64>,
}

pub struct AppState {
    pub c4: Mutex<C4State>,
    pub stream_handle: OutputStream,
    pub args: Args,
    pub audio_path: PathBuf,
}
