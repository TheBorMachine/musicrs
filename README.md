# musicrs

A desktop Rust client for Yandex Music. This repository starts with the API
layer: one crate that talks to `api.music.yandex.net`, and a small command line
tool on top of it.

```
crates/
  ym-api/      Async API client. No GUI, no platform code.
  ym-cli/      `ym`, a terminal client used to try the API.
  ym-desktop/  Desktop player with a 2000s skin. Real data, real audio.
```

## Status

The API layer works against the live service, with and without a token. The
desktop app loads the real library and plays real audio (checked on macOS).
Checked with a Plus account: sign-in, account, playlists, liked tracks, My Wave,
audio download and the batch download path. Yandex served MP3 320 for the
tested tracks; it has no FLAC for them, so a lossless request falls back to MP3
and the client says so.

The Yandex Music API is not public. It can change without notice.

## Build and run

```sh
cargo build --workspace
cargo run -p ym -- search "enter sandman" track
cargo run -p ym -- album 4766
cargo run -p ym -- download 57703 song.mp3
```

Crates: `serde`, `reqwest`, `hmac`/`sha2`/`md-5`/`base64` for signatures.

## Token

The API takes an OAuth token in `Authorization: OAuth <token>`.

Sign in with OAuth Device Flow:

```sh
cargo run -p ym -- login
```

The tool prints a URL and a short code. Open the URL, enter the code, and the
client gets the token. It saves the token in `.env.local` with mode 600. That
file is in `.gitignore`.

Without a token the catalog works, but every stream is a 30 second preview.

To use a token from somewhere else, run `export YM_TOKEN="<token>"` or pass
`--token`. The browser flow also works:
`https://oauth.yandex.ru/authorize?response_type=token&client_id=23cabbbdc6cd418abb4b39c32c41195d`

## Library use

```rust
use ym_api::{DownloadQuality, SearchType, YandexMusicClient};

let client = YandexMusicClient::anonymous();

let found = client.search("metallica", SearchType::Track, 0).await?;
for track in found.tracks.iter().flat_map(|section| &section.results) {
    println!("{track}  [{}]", track.id);
}

let album = client.album_with_tracks("4766").await?;
for track in album.tracks() {
    println!("{track}");
}

// Plain audio bytes. `Lossless` is FLAC when the track has it.
let bytes = client.download("57703", DownloadQuality::Lossless).await?;
std::fs::write("track.mp3", bytes)?;
```

For a full app, keep one `YandexMusicClient` in a shared state object and pass
it to the UI. The type is `Clone` and cheap to copy.

## What the client covers

| Area | Methods |
| --- | --- |
| Account | `account_status`, `account_about`, `uid` |
| Search | `search` (all, track, album, artist, playlist, podcast, podcast_episode) |
| Tracks | `track`, `tracks` (batch), `similar_tracks` |
| Albums | `album`, `album_with_tracks` |
| Artists | `artist`, `artist_tracks`, `artist_direct_albums` |
| Playlists | `user_playlists`, `user_playlist`, `playlist_by_uuid`, `liked_tracks` |
| Rotor (My Wave) | `rotor_tracks`, `rotor_feedback` |
| Download | `download_info`, `direct_link`, `file_info`, `file_info_batch`, `stream_url`, `download` |
| Escape hatch | `get_json_endpoint`, `get_result_endpoint` |

## How downloads are signed

Two flows exist:

1. `GET /tracks/{id}/download-info` returns a list of variants. Each has a
   `downloadInfoUrl` with an XML document. The link is
   `https://<host>/get-mp3/md5(salt + path + s)/<ts><path>` and lives for about
   one minute. Without Plus it gives a preview.
2. `GET /get-file-info` is what the web player uses. The request is signed with
   HMAC-SHA256 over `ts + trackIds + quality + codecs + transport`. The secret
   key is hardcoded in the web frontend, not sent by the API. `transport=raw`
   gives plain audio bytes. Batch requests need a token.

If a signature starts to fail with HTTP 403 `not-allowed`, the frontend key
changed. Update `FILE_INFO_SECRET_KEY` in `crates/ym-api/src/sign.rs`.

## Desktop player

```sh
cargo run -p ym-desktop
```

It uses the token from `.env.local` or `YM_TOKEN`, the same as the CLI.

What it does:

- Left side: your Yandex Music tabs as a folder tree (`WAVE`, `FAVOURITE`),
  with nesting: `MY WAVE`, `LIKED TRACKS`, and your playlists under `PLAYLISTS`.
  Click a folder to open or close it. The search field and the track list are
  below the tree. Hover any row or button for a tooltip explaining what it does.
- Right side: the visualizer, lyrics, LCD and transport.
- Plays audio through the default output device. Click a track once to play it;
  the currently playing track is marked in amber and the list scrolls to follow
  it as the queue advances. `Enter` replays the selected track.
- Transport: previous, a single play/pause key (it switches icon and lights up
  green while playing), stop, next, shuffle (`SHUF`) and repeat (`OFF` / `ALL` /
  `ONE`). The seek bar shows elapsed and total time; the volume row has a mute
  button and a percentage readout.
- `MY WAVE` loads the personal rotor station (`user:onyourwave`) and keeps
  fetching new tracks in the background as the queue runs low.
- `FIND` searches all categories at once and shows a compact `SEARCH: <query>` folder
  at the top of the tree with `TRACKS`, `ARTISTS`, `ALBUMS`, `PLAYLISTS`,
  `PODCASTS` and `EPISODES` (entity folders start closed). Use `X` to clear the
  query, `GO` (or Enter) to search, and `MORE` to load the next page; another
  page is also fetched in the background as the queue runs low. The green
  `MORE` highlight shows when more results are available. Shortcuts do not fire
  while the search field has focus.
- Sign in and out in the window. The `SIGN IN` button starts OAuth Device Flow:
  the dialog shows a short code and a copy button, and the app opens the page
  in your browser. The token goes to `.env.local`. `SIGN OUT` drops the token
  and removes it from `.env.local`. When signed out, the track list offers a
  `SIGN IN` button and explains that search still works anonymously.

The skin copies the small metal players of the early 2000s: beveled grey panels,
a green LCD and chunky buttons.

The display panel shows real audio, taken from the samples that go to the sound
card. Four modes, switch with the chips or the `V` key:

- `BARS` — spectrum bars with falling peak caps.
- `WAVE` — oscilloscope line of the newest samples.
- `MIRROR` — bars mirrored around the centre line.
- `AMB` — slow glow orbs that follow the low, middle and high bands, with
  rising droplets.

The analysis does this: mix to mono, Hann window, 2048 point FFT (`rustfft`),
40 log-spaced bands from 40 Hz to 16 kHz, then smoothing for attack and release.

Keyboard shortcuts:

| Key | Action |
| --- | --- |
| `Space`, `F8` | Play / pause (or start the selected track) |
| `←`, `F7` | Previous track |
| `→`, `F9` | Next track |
| `Enter` | Play the selected track |
| `↑` / `↓` | Volume up / down |
| `M` | Mute / unmute |
| `V` | Cycle visualizer mode |
| `/`, `Ctrl+F` | Focus the search field |
| `?`, `F1` | Show keyboard shortcuts (also the `KEYS` chip in the status bar) |
| `Esc` | Close help, leave the search field, or dismiss the newest notification |

Pressing `?` requires Shift on most keyboard layouts; `F1` is an alternative.

`F7`–`F9` are the media keys on Mac keyboards. If macOS handles them as system
media keys instead of passing them to the app, hold `Fn` while pressing them or
enable "Use F1, F2, etc. keys as standard function keys" in System Settings →
Keyboard.

Errors and warnings appear as stacked notifications in the top-right corner
instead of replacing the status line. Each notification has an amber (error /
warning) or green (info) accent, wraps long API errors, auto-dismisses after
10 / 7 / 4 seconds, pauses while the pointer rests on it, and can be closed
with its `X` button or `Esc`. Up to four notifications are shown at once;
repeating the same message refreshes it instead of stacking duplicates.

Flags for testing:

```sh
cargo run -p ym-desktop -- --screenshot /tmp/ui.png   # save one frame and quit
cargo run -p ym-desktop -- --selftest 57703         # check download, audio and analysis, muted
cargo run -p ym-desktop -- --vis wave               # pick a visualizer mode
cargo run -p ym-desktop -- --signin                  # open the sign-in dialog at start
cargo run -p ym-desktop -- --wave-prefetch 15        # My Wave buffer size (default 10)
```

My Wave starts fetching the next rotor batch when the remaining queue drops to
`YM_WAVE_PREFETCH` tracks (default `10`); `--wave-prefetch <N>` overrides it.

## Desktop notes

This version targets desktop only. The crate uses `reqwest` with `rustls-tls`,
which needs no system TLS library.

For a desktop app, keep the token in the OS keychain, not in a config file.
Keep it out of log lines.

## CLI

```
ym [--token <TOKEN>] <command>

login                    Sign in with OAuth Device Flow
account                  Show the signed-in account
search <text> [type]     Search (track, album, artist, playlist, podcast, podcast_episode, all)
track <id>               Show one track
album <id>               Show an album with its tracks
artist <id>              Show an artist and their albums
url <id> [quality]       Print a stream URL (lossless, nq, lq, preview)
download <id> [path]     Save the audio of a track
batch <id1,id2,...> [dir]  Get two or more tracks with one signed request
playlists                List your playlists
playlist <kind|uuid>     Show a playlist with its tracks
liked                    List your liked tracks
wave [station]           Get tracks from a rotor station
```

Files written by `download` go to the current directory by default.

## Licence

MIT. This project is not affiliated with Yandex.
