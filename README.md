# CS2 C4 Audio

CS2 C4 Audio listens to Counter-Strike 2 Game State Integration (GSI). It plays one audio file when `round.bomb` first becomes `planted`, and stops it when the bomb becomes `defused` or `exploded`, the round becomes `over`, or a new round/map begins.

It does not use traditional game events such as `bomb_planted`; GSI sends current state snapshots instead.

Based on **cskillconfirm**.

## Build

Install the Rust toolchain, then run:

```powershell
cd "C:\games\project\cskillconfirm-c4-audio"
cargo build --release
```

The executable is:

```text
target\release\cskillconfirm-c4-audio.exe
```

## GSI Setup

Copy `gamestate_integration_c4_audio.cfg` to:

```text
<Steam library>\steamapps\common\Counter-Strike Global Offensive\game\csgo\cfg\gamestate_integration_c4_audio.cfg
```

Restart CS2 after creating or changing the cfg.

## Usage

Place **exactly one WAV file** directly in the `sounds` directory.

The WAV file no longer needs to be named `bbkb.wav`. Its name can be anything, including spaces or Unicode characters.

For example:

```text
sounds\
└── my_custom_audio.wav
```

Then run:

```powershell
.\target\release\cskillconfirm-c4-audio.exe
```

The program automatically finds the WAV file in `sounds` and uses it as the C4 planted audio.

### Replacing the Audio

To use your own sound:

1. Open the `sounds` directory.
2. Delete the existing WAV file.
3. Put your own `.wav` file directly into `sounds`.
4. Start the program.

**You do not need to rename your WAV file to `bbkb.wav`.**

For example, all of these names are valid:

```text
sounds\alice.wav
sounds\40s_countdown.wav
sounds\my custom sound.wav
sounds\自定义倒计时.wav
```

Keep only one WAV file in `sounds` for normal use.

If multiple WAV files are present, they are sorted by file name and the first one is selected with a warning.

If no WAV file is present, the program exits safely with a clear error.

Subdirectories inside `sounds` are not scanned.

## Audio Variants

The `audio_variants` directory contains two alternative versions of the included audio.

They are provided as optional alternatives and are **not loaded directly from this directory**.

The two versions use slightly different timing:

- One version has better overall timing/alignment, but the final "Bang Bang Ka Bang" section is less well aligned.
- The other version has slightly worse overall timing/alignment, but the final "Bang Bang Ka Bang" section is better aligned.

To use one of them:

1. Delete the current WAV file from `sounds`.
2. Copy the WAV file you prefer from `audio_variants`.
3. Paste it directly into `sounds`.

There is no need to rename it.

## Advanced Options

You can explicitly override automatic WAV discovery or set the volume:

```powershell
.\target\release\cskillconfirm-c4-audio.exe --c4-audio "D:\Audio\c4.wav" --volume 0.8
```

List available audio devices:

```powershell
.\target\release\cskillconfirm-c4-audio