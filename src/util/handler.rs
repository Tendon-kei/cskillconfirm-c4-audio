use std::{fs::File, io::BufReader, sync::Arc};

use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use tracing::{error, info};

use super::state::{AppState, C4State};

#[derive(Debug, Deserialize)]
pub struct GsiUpdate {
    map: Option<MapState>,
    round: Option<RoundState>,
}

#[derive(Debug, Deserialize)]
struct MapState {
    name: Option<String>,
    phase: Option<String>,
    round: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct RoundState {
    phase: Option<String>,
    bomb: Option<String>,
}

fn stop_audio(state: &mut C4State, reason: &str) {
    if let Some(sink) = state.sink.take() {
        sink.stop();
        info!("stopped C4 audio: {reason}");
    }
}

pub async fn update(
    State(app_state): State<Arc<AppState>>,
    Json(data): Json<GsiUpdate>,
) -> StatusCode {
    let map_name = data.map.as_ref().and_then(|map| map.name.as_deref());
    let round_number = data.map.as_ref().and_then(|map| map.round);
    let map_phase = data.map.as_ref().and_then(|map| map.phase.as_deref());
    let round_phase = data.round.as_ref().and_then(|round| round.phase.as_deref());
    let bomb = data.round.as_ref().and_then(|round| round.bomb.as_deref());

    let mut state = app_state.c4.lock().await;

    let map_changed = matches!((&state.map_name, map_name), (Some(old), Some(new)) if old != new);
    let round_changed =
        matches!((state.round_number, round_number), (Some(old), Some(new)) if old != new);
    let new_round_phase = matches!(round_phase, Some("freezetime"));
    let map_not_live = matches!(map_phase, Some("warmup" | "intermission" | "gameover"));

    if map_changed || round_changed || new_round_phase || map_not_live {
        stop_audio(&mut state, "map or round changed");
        state.planted_this_round = false;
        if let Some(name) = map_name {
            state.map_name = Some(name.to_owned());
        }
        if let Some(number) = round_number {
            state.round_number = Some(number);
        }
        return StatusCode::OK;
    }

    if let Some(name) = map_name {
        state.map_name = Some(name.to_owned());
    }
    if let Some(number) = round_number {
        state.round_number = Some(number);
    }

    let terminal_bomb_state = matches!(bomb, Some("defused" | "exploded"));
    let round_ended = matches!(round_phase, Some("over"));
    if terminal_bomb_state || round_ended {
        stop_audio(&mut state, "bomb resolved or round ended");
        return StatusCode::OK;
    }

    if bomb == Some("planted") && !state.planted_this_round {
        // Latch before opening the file: a broken file must not cause every high-frequency
        // GSI update to retry playback and flood the log.
        state.planted_this_round = true;

        match File::open(&app_state.audio_path) {
            Ok(file) => match rodio::Decoder::new(BufReader::new(file)) {
                Ok(source) => {
                    stop_audio(&mut state, "new plant");
                    let sink = rodio::Sink::connect_new(app_state.stream_handle.mixer());
                    sink.set_volume(app_state.args.volume);
                    sink.append(source);
                    sink.play();
                    state.sink = Some(sink);
                    info!("C4 planted; playing {}", app_state.audio_path.display());
                }
                Err(err) => error!(
                    "cannot decode C4 audio {}: {err}",
                    app_state.audio_path.display()
                ),
            },
            Err(err) => error!(
                "cannot open C4 audio {}: {err}",
                app_state.audio_path.display()
            ),
        }
    }

    StatusCode::OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_gsi_fields_used_by_the_state_machine() {
        let update: GsiUpdate = serde_json::from_str(
            r#"{"map":{"name":"de_nuke","phase":"live","round":7},"round":{"phase":"live","bomb":"planted"}}"#,
        )
        .unwrap();

        assert_eq!(update.map.unwrap().round, Some(7));
        assert_eq!(update.round.unwrap().bomb.as_deref(), Some("planted"));
    }

    #[test]
    fn accepts_missing_sections_and_null_fields() {
        let update: GsiUpdate =
            serde_json::from_str(r#"{"map":null,"round":{"bomb":null}}"#).unwrap();
        assert!(update.map.is_none());
        assert!(update.round.unwrap().bomb.is_none());
    }
}
