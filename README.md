# CS2 C4 Audio

CS2 C4 Audio listens to Counter-Strike 2 Game State Integration (GSI). It plays one audio file when `round.bomb` first becomes `planted`, and stops it when the bomb becomes `defused` or `exploded`, the round becomes `over`, or a new round/map begins.

It does not use traditional game events such as `bomb_planted`; GSI sends current state snapshots instead.

## Build

Install the Rust toolchain, then run:

```powershell
cd "C:\games\project\cskillconfirm-c4-audio"
cargo build --release
```

The executable is `target\release\cskillconfirm-c4-audio.exe`.

## GSI setup

Copy `gamestate_integration_c4_audio.cfg` to:

```text
<Steam library>\steamapps\common\Counter-Strike Global Offensive\game\csgo\cfg\gamestate_integration_c4_audio.cfg
```

Restart CS2 after creating or changing the cfg.

## Usage

The default audio is `sounds\bbkb\bbkb.wav`. The program searches for it relative to the executable and its parent directories, then relative to the current working directory:

```powershell
.\target\release\cskillconfirm-c4-audio.exe
```

Use a different audio file or volume:

```powershell
.\target\release\cskillconfirm-c4-audio.exe --c4-audio "D:\Audio\c4.wav" --volume 0.8
```

List audio devices or select one:

```powershell
.\target\release\cskillconfirm-c4-audio.exe --list-devices
.\target\release\cskillconfirm-c4-audio.exe --device "Device name"
```

Run `cskillconfirm-c4-audio.exe --help` for all options.

## GSI states used

- Start once per round: `round.bomb == "planted"`.
- Stop: `round.bomb` is `defused` or `exploded`, or `round.phase == "over"`.
- Reset for another plant: `map.round` changes, `round.phase == "freezetime"`, the map name changes, or the map enters `warmup`, `intermission`, or `gameover`.

Missing or null sections in an individual payload do not reset the state and do not terminate the program.
Based on cskillconfirm ，并保留原项目要求的许可证和版权声明。