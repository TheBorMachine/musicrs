//! Small command line client for the Yandex Music API.
//!
//! Set `YM_TOKEN` (or pass `--token`) to sign in. Without a token you can
//! still search and read catalog data, but audio is a preview.

use std::env;
use std::process::ExitCode;

use ym_api::{DownloadQuality, SearchType, Track, YandexId, YandexMusicClient};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            print_hint(error.as_ref());
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mut token = env::var("YM_TOKEN")
        .ok()
        .or_else(|| env::var("YANDEX_MUSIC_TOKEN").ok())
        .or_else(token_from_dotenv);

    if let Some(position) = args.iter().position(|arg| arg == "--token") {
        if position + 1 < args.len() {
            token = Some(args.remove(position + 1));
            args.remove(position);
        }
    }

    let client = match token {
        Some(token) => YandexMusicClient::with_token(token),
        None => YandexMusicClient::anonymous(),
    };

    let command = args.first().map(String::as_str).unwrap_or("help");
    let rest = &args[args.len().min(1)..];

    match command {
        "login" => login().await?,
        "account" => account(&client).await?,
        "search" => search(&client, rest).await?,
        "track" => track(&client, rest).await?,
        "album" => album(&client, rest).await?,
        "artist" => artist(&client, rest).await?,
        "url" => url(&client, rest).await?,
        "download" => download(&client, rest).await?,
        "batch" => batch(&client, rest).await?,
        "playlists" => playlists(&client).await?,
        "playlist" => playlist(&client, rest).await?,
        "liked" => liked(&client).await?,
        "wave" => wave(&client, rest).await?,
        "help" | "--help" | "-h" => print_help(),
        other => {
            eprintln!("unknown command: {other}\n");
            print_help();
            return Err("unknown command".into());
        }
    }
    Ok(())
}

/// Read the token from `.env.local` or `.env` in the current directory.
/// Both files are in `.gitignore`.
fn token_from_dotenv() -> Option<String> {
    [".env.local", ".env"].iter().find_map(|path| {
        std::fs::read_to_string(path)
            .ok()
            .as_deref()
            .and_then(|text| {
                parse_dotenv("YM_TOKEN", text).or_else(|| parse_dotenv("YANDEX_MUSIC_TOKEN", text))
            })
    })
}

fn parse_dotenv(key: &str, text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

/// Explain the common token problems, so an empty 403 is not a mystery.
fn print_hint(error: &(dyn std::error::Error + 'static)) {
    let Some(error) = error.downcast_ref::<ym_api::Error>() else {
        return;
    };
    if error.is_missing_scopes() {
        eprintln!(
            "hint: this token has no Yandex Music scopes. Get a token for the Music \
             client id 23cabbbdc6cd418abb4b39c32c41195d and set YM_TOKEN again."
        );
    } else if error.is_unauthorized() {
        eprintln!("hint: the token is not valid. Get a new one and set YM_TOKEN again.");
    } else if error.is_forbidden() {
        eprintln!(
            "hint: the API refused the request. Check that the token belongs to a Yandex \
             Music account and has the Music scopes."
        );
    }
}

fn print_help() {
    println!(
        "ym - Yandex Music command line client

USAGE:
  ym [--token <OAUTH_TOKEN>] <COMMAND> [ARGS]

COMMANDS:
  login                    Sign in with OAuth Device Flow, save the token to .env.local
  account                  Show the signed-in account
  search <text> [type]     Search (type: track, album, artist, playlist, podcast, podcast_episode, all)
  track <id>               Show one track
  album <id>               Show an album with its tracks
  artist <id>              Show an artist and their albums
  url <id> [quality]       Print a stream URL (quality: lossless, nq, lq, preview)
  download <id> [path]     Save the audio of a track
  batch <id1,id2,...> [dir]  Get two or more tracks at once with one signed request
  playlists                List your playlists
  playlist <kind> [uid]    Show a playlist with its tracks
  liked                    List your liked tracks
  wave [station]           Get tracks from a rotor station

TOKEN:
  Set YM_TOKEN, put it in .env.local, or pass --token.
  Without a token only previews play."
    );
}

/// OAuth Device Flow: print the code, wait for the user, save the token.
async fn login() -> Result<(), Box<dyn std::error::Error>> {
    let auth = ym_api::DeviceAuth::new();
    let code = auth.request_code().await?;

    println!("1. Open {}", code.verification_url);
    println!("2. Enter the code: {}", code.user_code);
    println!(
        "The code works for {} minutes. Waiting for confirmation...",
        code.expires_in / 60
    );

    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(code.expires_in.max(60));
    let token = loop {
        if let Some(token) = auth.poll_token(&code.device_code).await? {
            break token;
        }
        if std::time::Instant::now() >= deadline {
            return Err("the code expired before you confirmed it".into());
        }
        tokio::time::sleep(code.poll_interval()).await;
    };

    let path = save_token(&token.access_token)?;
    println!("Signed in. Token saved to {path}");

    let client = YandexMusicClient::with_token(token.access_token);
    match client.account_status().await?.account {
        Some(account) => println!(
            "Account: {} (uid {})",
            account.display_name.or(account.login).unwrap_or_default(),
            account.uid.map(|uid| uid.to_string()).unwrap_or_default()
        ),
        None => println!("The token works, but the account has no profile."),
    }
    Ok(())
}

/// Put the token in `.env.local`, keep other lines, and restrict the file.
fn save_token(token: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = ".env.local";
    let mut content = String::new();
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            if line.starts_with("YM_TOKEN=") {
                continue;
            }
            content.push_str(line);
            content.push('\n');
        }
    }
    content.push_str(&format!("YM_TOKEN={token}\n"));
    std::fs::write(path, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(path.to_string())
}

async fn account(client: &YandexMusicClient) -> Result<(), Box<dyn std::error::Error>> {
    let status = client.account_status().await?;
    match status.account {
        Some(account) => {
            println!(
                "uid: {}\nlogin: {}\nname: {}",
                account.uid.map(|uid| uid.to_string()).unwrap_or_default(),
                account.login.unwrap_or_default(),
                account
                    .display_name
                    .or(account.full_name)
                    .unwrap_or_default()
            );
            if let Ok(about) = client.account_about().await {
                println!("plus: {}", about.has_plus.unwrap_or(false));
            }
        }
        None => println!("anonymous (no token)"),
    }
    Ok(())
}

async fn search(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let text = args.first().ok_or("usage: ym search <text> [type]")?;
    let kind = match args.get(1).map(String::as_str) {
        None | Some("all") => SearchType::All,
        Some("track") | Some("tracks") => SearchType::Track,
        Some("album") | Some("albums") => SearchType::Album,
        Some("artist") | Some("artists") => SearchType::Artist,
        Some("playlist") | Some("playlists") => SearchType::Playlist,
        Some("podcast") | Some("podcasts") => SearchType::Podcast,
        Some("podcast_episode") | Some("episode") | Some("episodes") => SearchType::PodcastEpisode,
        Some(other) => return Err(format!("unknown search type: {other}").into()),
    };

    let result = client.search(text, kind, 0).await?;

    if let Some(tracks) = &result.tracks {
        println!(
            "tracks ({}):",
            tracks.total.unwrap_or(tracks.results.len() as u32)
        );
        for (index, track) in tracks.results.iter().enumerate() {
            println!("{:>2}. {track}  [id {}]", index + 1, track.id);
        }
    }
    if let Some(albums) = &result.albums {
        println!(
            "\nalbums ({}):",
            albums.total.unwrap_or(albums.results.len() as u32)
        );
        for album in &albums.results {
            println!("  {album}  {}  [id {}]", album.artists_line(), album.id);
        }
    }
    if let Some(artists) = &result.artists {
        println!(
            "\nartists ({}):",
            artists.total.unwrap_or(artists.results.len() as u32)
        );
        for artist in &artists.results {
            let id = artist
                .id
                .as_ref()
                .map(|id| id.to_string())
                .unwrap_or_default();
            println!("  {}  [id {id}]", artist.name);
        }
    }
    if let Some(playlists) = &result.playlists {
        println!(
            "\nplaylists ({}):",
            playlists.total.unwrap_or(playlists.results.len() as u32)
        );
        for playlist in &playlists.results {
            println!(
                "  {} ({} tracks)  {}",
                playlist.title,
                playlist.track_count.unwrap_or(0),
                playlist.web_url().unwrap_or_default()
            );
        }
    }
    Ok(())
}

async fn track(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let id = args.first().ok_or("usage: ym track <id>")?;
    let track = client.track(id).await?;
    print_track(&track);
    Ok(())
}

async fn album(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let id = args.first().ok_or("usage: ym album <id>")?;
    let album = client.album_with_tracks(id).await?;
    println!(
        "{album}  {}\n{} tracks\n{}",
        album.artists_line(),
        album.tracks().count(),
        album.web_url()
    );
    for track in album.tracks() {
        println!("  {track}  [id {}]", track.id);
    }
    Ok(())
}

async fn artist(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let id = args.first().ok_or("usage: ym artist <id>")?;
    let artist = client.artist(id).await?;
    println!(
        "{}  [id {}]",
        artist.name,
        artist
            .id
            .as_ref()
            .map(|id| id.to_string())
            .unwrap_or_default()
    );
    for album in client.artist_direct_albums(id).await? {
        println!("  {album}  [id {}]", album.id);
    }
    Ok(())
}

fn print_track(track: &Track) {
    println!("{track}");
    println!("id:      {}", track.id);
    println!(
        "album:   {}",
        track.album().map(|a| a.to_string()).unwrap_or_default()
    );
    println!("page:    {}", track.web_url());
    if let Some(cover) = track.cover_url("400x400") {
        println!("cover:   {cover}");
    }
    if let Some(available) = track.available {
        println!("available: {available}");
    }
}

async fn url(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let id = args.first().ok_or("usage: ym url <id> [quality]")?;
    let quality = parse_quality(args.get(1).map(String::as_str));
    let info = client.file_info(id, quality).await?;
    match info.stream_url() {
        Some(url) => println!("{url}"),
        None => return Err("the API sent no stream URL".into()),
    }
    if info.is_preview() {
        eprintln!("note: this is a preview stream. A token of a Plus account gives full audio.");
    }
    Ok(())
}

async fn download(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let id = args.first().ok_or("usage: ym download <id> [path]")?;
    let quality = DownloadQuality::Lossless;

    let track = client.track(id).await.ok();
    let info = client.file_info(id, quality).await?;
    let url = info
        .stream_url()
        .ok_or("the API sent no stream URL")?
        .to_string();
    let bytes = client.http().get(url).send().await?.bytes().await?;

    let path = match args.get(1) {
        Some(path) => path.clone(),
        None => {
            let name = match &track {
                Some(track) => format!("{} - {}", track.artists_line(), track.title),
                None => format!("track-{id}"),
            };
            format!("{}.{}", sanitize(&name), info.extension())
        }
    };
    std::fs::write(&path, &bytes)?;

    println!(
        "saved {path} ({} KiB, {})",
        bytes.len() / 1024,
        codec_line(&info)
    );
    if info.is_preview() {
        eprintln!("note: preview only. Use a token of a Plus account for full audio.");
    } else if quality == DownloadQuality::Lossless && !info.is_lossless() {
        eprintln!("note: Yandex has no FLAC for this track. The file is the best lossy version.");
    }
    Ok(())
}

fn codec_line(info: &ym_api::StreamDownloadInfo) -> String {
    let codec = info.codec.clone().unwrap_or_else(|| "mp3".to_string());
    match info.bitrate {
        Some(bitrate) => format!("{codec} {bitrate} kbps"),
        None => codec,
    }
}

async fn playlists(client: &YandexMusicClient) -> Result<(), Box<dyn std::error::Error>> {
    let uid = client
        .uid()
        .await?
        .ok_or("no account: set YM_TOKEN to list your playlists")?;
    let playlists = client.user_playlists(uid).await?;
    for playlist in playlists {
        println!(
            "{:>6}  {:<40} {:>4} tracks",
            playlist
                .kind
                .as_ref()
                .map(|k| k.to_string())
                .unwrap_or_default(),
            playlist.title,
            playlist.track_count.unwrap_or(0)
        );
    }
    Ok(())
}

async fn playlist(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let kind = args.first().ok_or("usage: ym playlist <kind|uuid> [uid]")?;
    let playlist = if kind.contains('.') || kind.parse::<u64>().is_err() {
        // A playlist uuid such as `lk.8edd...` or `ch.448d...`.
        client.playlist_by_uuid(kind).await?
    } else {
        let uid = match args.get(1) {
            Some(uid) => uid.parse::<u64>()?,
            None => client
                .uid()
                .await?
                .ok_or("no account: give a uid or set YM_TOKEN")?,
        };
        client.user_playlist(uid, kind).await?
    };
    println!(
        "{} — {} tracks{}",
        playlist.title,
        playlist.track_count.unwrap_or(0),
        playlist
            .web_url()
            .map(|url| format!("\n{url}"))
            .unwrap_or_default()
    );
    for (index, track) in playlist.full_tracks().enumerate() {
        println!("{:>4}. {track}  [id {}]", index + 1, track.id);
    }
    Ok(())
}

async fn liked(client: &YandexMusicClient) -> Result<(), Box<dyn std::error::Error>> {
    let uid = client
        .uid()
        .await?
        .ok_or("no account: set YM_TOKEN to list your liked tracks")?;
    let ids = client.liked_tracks(uid).await?;
    println!("liked tracks: {}", ids.len());

    for chunk in ids.chunks(50) {
        let tracks = client.tracks(chunk).await?;
        for track in tracks {
            println!("{track}  [id {}]", track.id);
        }
    }
    Ok(())
}

async fn wave(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let station = args
        .first()
        .map(String::as_str)
        .unwrap_or("user:onyourwave");
    let result = client.rotor_tracks(station, None).await?;
    for track in result.tracks() {
        println!("{track}  [id {}]", track.id);
    }
    Ok(())
}

async fn batch(
    client: &YandexMusicClient,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let list = args.first().ok_or("usage: ym batch <id1,id2,...> [dir]")?;
    let dir = args.get(1).map(String::as_str).unwrap_or(".");
    let ids: Vec<YandexId> = list
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(YandexId::from)
        .collect();
    if ids.is_empty() {
        return Err("no track ids".into());
    }

    let infos = client
        .file_info_batch(&ids, DownloadQuality::Lossless)
        .await?;
    println!(
        "batch answer: {} options for {} ids",
        infos.len(),
        ids.len()
    );
    std::fs::create_dir_all(dir)?;
    let mut lossy = false;

    for (index, info) in infos.iter().enumerate() {
        let id = ids
            .get(index)
            .map(|id| id.to_string())
            .unwrap_or_else(|| index.to_string());
        let Some(url) = info.stream_url().map(str::to_string) else {
            eprintln!("id {id}: no stream URL");
            continue;
        };
        let bytes = client.http().get(url).send().await?.bytes().await?;
        let path = format!("{dir}/{id}.{}", info.extension());
        std::fs::write(&path, &bytes)?;
        println!(
            "saved {path} ({} KiB, {})",
            bytes.len() / 1024,
            codec_line(info)
        );
        if !info.is_lossless() {
            lossy = true;
        }
    }
    if lossy {
        eprintln!("note: Yandex has no FLAC for some of these tracks. Those files are the best lossy version.");
    }
    Ok(())
}

fn parse_quality(value: Option<&str>) -> DownloadQuality {
    match value {
        Some("lossless") | Some("flac") => DownloadQuality::Lossless,
        Some("lq") | Some("low") => DownloadQuality::Low,
        Some("preview") => DownloadQuality::Preview,
        _ => DownloadQuality::High,
    }
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            other => other,
        })
        .collect::<String>()
        .trim()
        .to_string()
}
