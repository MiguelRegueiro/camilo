<h1 align="left"><img src="assets/logo.png" width="64" alt="camilo logo" align="absmiddle" />&nbsp;camilo</h1>

Terminal camera app for Kitty.

Take photos, record videos, and control the camera from a terminal UI.

## Features

- **Photo and video capture** — switch modes from the sidebar and use the shutter control
- **Live preview** — low-latency camera feed with optional horizontal mirroring
- **Audio recording** — use the default microphone or choose an input explicitly
- **Camera settings** — choose device, resolution, FPS, output folder, and preview backend
- **Self-timer and thumbnails** — countdown capture plus latest-capture preview

## Requirements

- Kitty
- V4L2 camera device
- FFmpeg for fallback preview and recording

On FreeBSD, expose webcams with `webcamd`, usually as `/dev/video0`.

## Install from crates.io

```sh
cargo install camilo
```

## Run from source

Install Rust 1.96+ and the native camera/media dependencies, then run:

```sh
cargo run --release
```

## CLI

```text
camilo [options]
```

Flags:

- `--device <path>` — select the V4L2 camera device
- `--width <px>` / `--height <px>` / `--fps <n>` — set capture size and frame rate
- `--preview-backend <auto|v4l2|ffmpeg>` — choose direct V4L2 preview or ffmpeg fallback
- `--picture-dir <path>` — choose where photos are saved
- `--video-dir <path>` — choose where videos are saved
- `--mirror-horizontal` / `--no-mirror-horizontal` — control preview mirroring
- `--audio-input <name>` — choose the microphone/input used for video recording
- `--no-audio` — record video without audio
- `--camera-info` — print selected camera mode information and exit
- `--force` — bypass Kitty terminal detection

## Config

camilo reads configuration from `~/.config/camilo/config.toml`:

```toml
picture_dir = "~/Pictures/Camera"
video_dir = "~/Videos/Camera"
# device = "/dev/video0"
# width = 1920
# height = 1080
# fps = 30
# preview_backend = "auto" # auto | v4l2 | ffmpeg
# mirror_horizontal = true
# gallery_date_format = "DD-MM-YYYY"
# audio = true
# audio_input = "default"
```

By default, photos go to `Pictures/Camera` and videos go to `Videos/Camera`
using the user's XDG media directories when available. Filenames look like
`Photo from YYYY-MM-DD HH-MM-SS.microseconds.jpg` and
`Recording from YYYY-MM-DD HH-MM-SS.microseconds.mp4`.

Gallery dates default to `DD-MM-YYYY`. Use `DD`, `MM`, and `YYYY` once each
in any order, with optional dashes, slashes, dots, or spaces between them.
For example, set `gallery_date_format = "MM-DD-YYYY"` or
`gallery_date_format = "YYYY/MM/DD"`.

<details>
<summary><strong>Controls</strong></summary>

- Click the shutter button or press Space to take a photo or start/stop video recording
- Click the mode switch or press Tab to toggle photo/video mode
- Click the timer control or press `t` to cycle the self-timer
- Click the latest photo thumbnail or press `g` to open the gallery
- Use the gallery arrows or left/right arrow keys to browse one photo at a time
- Scroll to zoom around the pointer, with or without `Ctrl`. Click and drag to pan a zoomed photo.
- Use Page Up and Page Down to jump 10 photos toward older and newer photos, respectively
- Press Home for the oldest photo or End for the newest
- Click the trash button or press `d` or Delete to move a photo to Trash after confirmation
- Press `D` or Shift+Delete to open the permanent deletion prompt
- In either prompt, use Left or Right to select a button, Enter to activate it, or Esc to cancel
- Press `Esc` or click the close button to leave the gallery
- Press `q` to quit

</details>
