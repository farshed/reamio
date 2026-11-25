# Reamio

Debloated Stremio desktop shell built with Tauri.

Compared to the official shell, it has quicker startup, faster navigation, and lower memory footprint.

## Requirements

- Rust and Bun
- libmpv (macOS: `brew install mpv`, or `bun run sidecars --download-mpv`). Set `MPV_LIB_DIR` if it is not found through `pkg-config`.
- ffmpeg and ffprobe on your `PATH` for development, or `FFMPEG_DIR` pointing to static builds.

## Setup

```sh
bun install
bun run sidecars   # downloads Node and server.js, copies ffmpeg/ffprobe
```

Release builds use `bun run sidecars --download-ffmpeg --download-mpv`, which downloads static ffmpeg/ffprobe and, on macOS, IINA's libmpv build. These run on older macOS than Homebrew's.

## Run and build

```sh
bun run dev
bun run build
```

## Options

- `--development`: load the web UI from `http://127.0.0.1:11470` and do not start the streaming server
- `--streaming-server`: with `--development`, start the streaming server anyway
- `--staging`: load the web UI from `https://staging.strem.io`
- `--webui-url=<url>`: load the web UI from a custom URL

## Status

macOS and Linux work. Windows support is planned.
