use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Vec2};
use ym_api::{Album, Artist, DownloadQuality, Playlist, Track, YandexMusicClient};

use crate::types::{
    BgMsg, LaunchOptions, Node, Notice, NoticeKind, RepeatMode, SearchResults, SignIn, VisMode,
};
use crate::analyzer::Analyzer;
use crate::audio;
use crate::constants::*;
use crate::util::*;

/// Default number of tracks to keep buffered in My Wave before fetching more.
pub(crate) const DEFAULT_WAVE_PREFETCH: usize = 10;
/// Maximum number of notifications stacked on screen at once.
const MAX_NOTICES: usize = 4;
/// Upper bound on search result pages fetched in one session.
const MAX_SEARCH_PAGES: u32 = 10;

pub(crate) struct App {
    pub(crate) client: YandexMusicClient,
    pub(crate) rt: tokio::runtime::Runtime,
    pub(crate) tx: Sender<BgMsg>,
    pub(crate) rx: Receiver<BgMsg>,

    pub(crate) library_loading: bool,
    pub(crate) account: Option<String>,
    pub(crate) liked: Vec<Track>,
    pub(crate) playlists: Vec<Playlist>,
    pub(crate) albums: Vec<Album>,
    pub(crate) artists: Vec<Artist>,
    pub(crate) podcasts: Vec<Album>,

    pub(crate) node: Node,
    pub(crate) list_title: String,
    pub(crate) list: Vec<Track>,
    pub(crate) selection: Option<usize>,
    pub(crate) open_wave: bool,
    pub(crate) open_favourite: bool,
    pub(crate) open_playlists: bool,
    pub(crate) open_albums: bool,
    pub(crate) open_artists: bool,
    pub(crate) open_podcasts: bool,
    pub(crate) search: String,
    pub(crate) searching: bool,
    pub(crate) search_results: Option<SearchResults>,
    pub(crate) wave_active: bool,
    pub(crate) wave_loading: bool,
    pub(crate) wave_queue: Option<String>,
    pub(crate) wave_waiting: bool,
    pub(crate) wave_prefetch: usize,

    pub(crate) current: Option<Track>,
    pub(crate) lyrics: Option<String>,
    pub(crate) lyrics_track: Option<String>,
    pub(crate) quality_label: String,
    pub(crate) buffering: bool,
    pub(crate) playing: bool,
    pub(crate) volume: f32,
    pub(crate) saved_volume: f32,
    pub(crate) seek_drag: Option<f32>,
    pub(crate) shuffle: bool,
    pub(crate) repeat: RepeatMode,
    pub(crate) show_help: bool,
    pub(crate) search_focus_requested: bool,
    pub(crate) scroll_to_selection: Option<usize>,

    pub(crate) audio: Option<audio::Audio>,
    pub(crate) analyzer: Analyzer,
    pub(crate) vis_mode: VisMode,
    pub(crate) last_frame: Instant,
    pub(crate) status: String,
    pub(crate) started: Instant,

    pub(crate) screenshot: Option<String>,
    pub(crate) screenshot_wanted: bool,
    pub(crate) autoplay: bool,

    pub(crate) signin: Option<SignIn>,
    pub(crate) signin_gen: u64,
    pub(crate) token_from_env: bool,

    pub(crate) notices: Vec<Notice>,
    pub(crate) notice_gen: u64,
}

impl App {
    pub(crate) fn new(
        cc: &eframe::CreationContext<'_>,
        client: YandexMusicClient,
        options: LaunchOptions,
    ) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = PANEL;
        visuals.extreme_bg_color = PANEL_DARK;
        visuals.override_text_color = Some(TEXT);
        cc.egui_ctx.set_visuals(visuals);

        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(4.0, 4.0);
        style.spacing.button_padding = Vec2::new(6.0, 2.0);
        cc.egui_ctx.set_style(style);

        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime");
        let (tx, rx) = channel();
        let audio = audio::Audio::new();
        let has_token = client.token().is_some();

        let mut app = Self {
            client,
            rt,
            tx,
            rx,
            library_loading: has_token && !options.start_signin,
            account: None,
            liked: Vec::new(),
            playlists: Vec::new(),
            albums: Vec::new(),
            artists: Vec::new(),
            podcasts: Vec::new(),
            node: Node::Liked,
            list_title: String::from("LIKED TRACKS"),
            list: Vec::new(),
            selection: None,
            open_wave: false,
            open_favourite: true,
            open_playlists: false,
            open_albums: false,
            open_artists: false,
            open_podcasts: false,
            search: String::new(),
            searching: false,
            search_results: None,
            wave_active: false,
            wave_loading: false,
            wave_queue: None,
            wave_waiting: false,
            wave_prefetch: options.wave_prefetch,
            current: None,
            lyrics: None,
            lyrics_track: None,
            quality_label: String::from("--- KBPS"),
            buffering: false,
            playing: false,
            volume: session_value("volume")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.8),
            saved_volume: 0.8,
            seek_drag: None,
            shuffle: session_value("shuffle")
                .map(|v| v == "true")
                .unwrap_or(false),
            repeat: match session_value("repeat").as_deref() {
                Some("Playlist") => RepeatMode::Playlist,
                Some("Track") => RepeatMode::Track,
                _ => RepeatMode::Off,
            },
            show_help: false,
            search_focus_requested: false,
            scroll_to_selection: None,
            audio,
            analyzer: Analyzer::new(),
            vis_mode: options.initial_mode,
            last_frame: Instant::now(),
            status: if has_token {
                String::from("CONNECTING")
            } else {
                String::from("NO TOKEN")
            },
            started: Instant::now(),
            screenshot: options.screenshot,
            screenshot_wanted: false,
            autoplay: options.autoplay,
            signin: None,
            signin_gen: 0,
            token_from_env: options.token_from_env,
            notices: Vec::new(),
            notice_gen: 0,
        };
        app.saved_volume = if app.volume > 0.0 { app.volume } else { 0.8 };
        if options.start_signin {
            app.start_sign_in();
        } else {
            app.load_library();
        }
        app
    }

    /// Show a transient notification instead of overwriting the status line.
    pub(crate) fn notify(&mut self, kind: NoticeKind, message: impl Into<String>) {
        let message = message.into();
        if let Some(existing) = self.notices.iter_mut().find(|n| n.message == message) {
            existing.kind = kind;
            existing.created = Instant::now();
            return;
        }
        self.notice_gen += 1;
        self.notices.push(Notice {
            id: self.notice_gen,
            kind,
            message,
            created: Instant::now(),
        });
        if self.notices.len() > MAX_NOTICES {
            self.notices.remove(0);
        }
    }

    pub(crate) fn notify_error(&mut self, message: impl Into<String>) {
        self.notify(NoticeKind::Error, message);
    }

    pub(crate) fn notify_warning(&mut self, message: impl Into<String>) {
        self.notify(NoticeKind::Warning, message);
    }

    pub(crate) fn notify_info(&mut self, message: impl Into<String>) {
        self.notify(NoticeKind::Info, message);
    }

    pub(crate) fn tick_notices(&mut self) {
        self.notices
            .retain(|notice| notice.created.elapsed() < notice.kind.lifetime());
    }

    pub(crate) fn dismiss_notice(&mut self, id: u64) {
        self.notices.retain(|notice| notice.id != id);
    }

    /// Keep a notification visible while the pointer rests on it.
    pub(crate) fn hold_notice(&mut self, id: u64) {
        if let Some(notice) = self.notices.iter_mut().find(|notice| notice.id == id) {
            notice.created = Instant::now();
        }
    }

    /// Start the OAuth device flow: get a code, show it, wait for the token.
    pub(crate) fn start_sign_in(&mut self) {
        self.signin_gen += 1;
        let gen = self.signin_gen;
        let cancel = Arc::new(AtomicBool::new(false));
        self.signin = Some(SignIn {
            gen,
            user_code: None,
            url: None,
            deadline: None,
            error: None,
            cancel: Arc::clone(&cancel),
        });
        self.status = String::from("SIGN IN · REQUESTING CODE");

        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let auth = ym_api::DeviceAuth::new();
            let code = match auth.request_code().await {
                Ok(code) => code,
                Err(error) => {
                    let _ = tx.send(BgMsg::AuthFailed {
                        gen,
                        msg: error.to_string(),
                    });
                    return;
                }
            };
            open_browser(&code.verification_url);
            let _ = tx.send(BgMsg::AuthCode {
                gen,
                user_code: code.user_code.clone(),
                url: code.verification_url.clone(),
                expires_in: code.expires_in,
            });

            let deadline = Instant::now() + Duration::from_secs(code.expires_in.max(60));
            loop {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                match auth.poll_token(&code.device_code).await {
                    Ok(Some(token)) => {
                        let check = YandexMusicClient::with_token(token.access_token.clone());
                        let name = match check.account_status().await {
                            Ok(status) => status
                                .account
                                .and_then(|account| account.display_name.or(account.login)),
                            Err(_) => None,
                        };
                        let _ = tx.send(BgMsg::SignedIn {
                            gen,
                            token: token.access_token,
                            name,
                        });
                        return;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let _ = tx.send(BgMsg::AuthFailed {
                            gen,
                            msg: error.to_string(),
                        });
                        return;
                    }
                }
                if Instant::now() >= deadline {
                    let _ = tx.send(BgMsg::AuthFailed {
                        gen,
                        msg: String::from("the code expired"),
                    });
                    return;
                }
                tokio::time::sleep(code.poll_interval()).await;
            }
        });
    }

    pub(crate) fn cancel_sign_in(&mut self) {
        if let Some(signin) = &self.signin {
            signin.cancel.store(true, Ordering::Relaxed);
        }
        self.signin = None;
        self.signin_gen += 1;
        self.status = String::from("SIGN IN CANCELED");
    }

    /// Keep the token, save it, and load the library of the new account.
    pub(crate) fn finish_sign_in(&mut self, token: String, name: Option<String>) {
        self.signin = None;
        self.client.set_token(Some(token.clone()));
        let _ = save_dotenv_token(&token);
        let saved = save_token_file(&token);

        self.account = name;
        if let Some(audio) = &self.audio {
            audio.stop();
        }
        self.current = None;
        self.playing = false;
        self.buffering = false;
        self.selection = None;
        self.liked.clear();
        self.playlists.clear();
        self.list.clear();
        self.list_title = String::from("LIKED TRACKS");
        self.node = Node::Liked;
        self.open_wave = false;
        self.open_favourite = true;
        self.open_playlists = false;
        self.status = String::from("SIGNED IN");
        if let Err(error) = saved {
            self.notify_warning(format!("Cannot save token to .env.local: {error}"));
        }
        self.library_loading = true;
        self.load_library();
    }

    /// Drop the token and go back to anonymous use.
    pub(crate) fn sign_out(&mut self) {
        if let Some(signin) = &self.signin {
            signin.cancel.store(true, Ordering::Relaxed);
        }
        self.signin = None;
        self.signin_gen += 1;
        if let Some(audio) = &self.audio {
            audio.stop();
        }
        self.client.set_token(None);
        let _ = clear_dotenv_token();
        let cleared = clear_token_file();

        self.account = None;
        self.current = None;
        self.quality_label = String::from("--- KBPS");
        self.playing = false;
        self.buffering = false;
        self.selection = None;
        self.liked.clear();
        self.playlists.clear();
        self.list.clear();
        self.list_title = String::from("LIKED TRACKS");
        self.node = Node::Liked;
        self.open_wave = false;
        self.open_favourite = true;
        self.open_playlists = false;
        self.library_loading = false;
        self.status = String::from("SIGNED OUT");
        if self.token_from_env {
            self.notify_warning("Remove YM_TOKEN from the environment to stay signed out");
        } else if let Err(error) = cleared {
            self.notify_warning(format!("Cannot edit .env.local: {error}"));
        }
    }

    pub(crate) fn load_library(&self) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        if client.token().is_none() {
            let _ = self.tx.send(BgMsg::Error(String::from(
                "Sign in to load your library. Use the SIGN IN button in the title bar.",
            )));
            return;
        }
        self.rt.spawn(async move {
            let uid = match client.account_status().await {
                Ok(status) => status.uid(),
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load your library: {error}"
                    )));
                    return;
                }
            };
            let Some(uid) = uid else {
                let _ = tx.send(BgMsg::Error(String::from(
                    "The signed-in token has no account.",
                )));
                return;
            };
            if let Ok(about) = client.account_about().await {
                let name = about
                    .display_name
                    .or(about.login)
                    .unwrap_or_else(|| format!("UID {uid}"));
                let plus = if about.has_plus.unwrap_or(false) {
                    "PLUS"
                } else {
                    "FREE"
                };
                let _ = tx.send(BgMsg::Account(format!("{name} · {plus}")));
            }

            let ids = client.liked_tracks(uid).await.unwrap_or_default();
            let mut liked = Vec::with_capacity(ids.len());
            for chunk in ids.chunks(50) {
                match client.tracks(chunk).await {
                    Ok(mut tracks) => liked.append(&mut tracks),
                    Err(_) => break,
                }
            }
            let playlists = client.user_playlists(uid).await.unwrap_or_default();
            let albums = client.user_liked_albums(uid).await.unwrap_or_default();
            let artists = client.user_liked_artists(uid).await.unwrap_or_default();
            let podcast_ids = client.landing_podcasts().await.unwrap_or_default();
            let mut podcasts = Vec::new();
            for id in podcast_ids.into_iter().take(20) {
                if let Ok(album) = client.album(&id.to_string()).await {
                    podcasts.push(album);
                }
            }
            let _ = tx.send(BgMsg::Library {
                liked,
                playlists,
                albums,
                artists,
                podcasts,
            });
        });
    }

    pub(crate) fn load_playlist(&self, kind: String, title: String) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let uid = match client.account_status().await {
                Ok(status) => status.uid(),
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load playlist \"{title}\": {error}"
                    )));
                    return;
                }
            };
            let Some(uid) = uid else {
                return;
            };
            match client.user_playlist(uid, &kind).await {
                Ok(playlist) => {
                    let tracks = playlist.full_tracks().cloned().collect::<Vec<_>>();
                    let _ = tx.send(BgMsg::List {
                        title: format!("{title} · {} TRACKS", tracks.len()),
                        tracks,
                    });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load playlist \"{title}\": {error}"
                    )));
                }
            }
        });
    }

    pub(crate) fn load_album(&self, id: String, title: String) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            match client.album_with_tracks(&id).await {
                Ok(album) => {
                    let tracks: Vec<Track> = album.tracks().cloned().collect();
                    let _ = tx.send(BgMsg::List {
                        title: format!("{title} · {} TRACKS", tracks.len()),
                        tracks,
                    });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load album \"{title}\": {error}"
                    )));
                }
            }
        });
    }

    pub(crate) fn load_artist(&self, id: String, name: String) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            match client.artist_tracks(&id, 0).await {
                Ok(result) => {
                    let tracks = result.tracks;
                    let _ = tx.send(BgMsg::List {
                        title: format!("{name} · {} TRACKS", tracks.len()),
                        tracks,
                    });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load artist \"{name}\": {error}"
                    )));
                }
            }
        });
    }

    /// Search all categories at once: tracks, artists, albums, playlists and podcasts.
    pub(crate) fn run_search(&mut self, text: String) {
        self.searching = true;
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            match client.search(&text, ym_api::SearchType::All, 0).await {
                Ok(result) => {
                    let _ = tx.send(BgMsg::SearchPage {
                        query: text,
                        page: 0,
                        result: Box::new(result),
                    });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::SearchError {
                        query: text.clone(),
                        error: format!("Search for \"{text}\" failed: {error}"),
                    });
                }
            }
        });
    }

    /// Request the next page of grouped search results.
    pub(crate) fn load_search_more(&mut self) {
        let Some(results) = self.search_results.as_mut() else {
            return;
        };
        if results.loading_more || !results.has_more {
            return;
        }
        let query = results.query.clone();
        let page = results.page;
        results.loading_more = true;
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            match client.search(&query, ym_api::SearchType::All, page).await {
                Ok(result) => {
                    let _ = tx.send(BgMsg::SearchPage {
                        query,
                        page,
                        result: Box::new(result),
                    });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::SearchError {
                        query: query.clone(),
                        error: format!("Could not load more results for \"{query}\": {error}"),
                    });
                }
            }
        });
    }

    /// Load another search page before the listener reaches the end of the list.
    pub(crate) fn maybe_extend_search(&mut self) {
        if !matches!(self.node, Node::SearchTracks | Node::SearchEpisodes) {
            return;
        }
        let Some(results) = &self.search_results else {
            return;
        };
        if results.loading_more || !results.has_more {
            return;
        }
        if buffer_low(self.list.len(), self.selection, self.wave_prefetch) {
            self.load_search_more();
        }
    }

    fn apply_search_page(&mut self, query: String, page: u32, result: Box<ym_api::SearchResult>) {
        let incoming = SearchGroups::from_result(&result);
        let has_results = incoming.any();
        let fresh = page == 0
            || self
                .search_results
                .as_ref()
                .map(|results| results.query != query)
                .unwrap_or(true);

        if fresh {
            let mut results = SearchResults {
                query: query.clone(),
                open: true,
                ..Default::default()
            };
            incoming.merge_into(&mut results);
            results.page = 1;
            results.has_more = has_results && results.page <= MAX_SEARCH_PAGES;
            self.search_results = Some(results);
            self.reset_wave();
            self.node = Node::SearchTracks;
            self.selection = None;
            self.list = self.search_results.as_ref().unwrap().tracks.clone();
        } else if let Some(results) = self.search_results.as_mut() {
            incoming.merge_into(results);
            results.page = page + 1;
            results.has_more = has_results && results.page <= MAX_SEARCH_PAGES;
            match self.node {
                Node::SearchTracks => self.list = results.tracks.clone(),
                Node::SearchEpisodes => self.list = results.episodes.clone(),
                _ => {}
            }
        }

        self.list_title = format!(
            "SEARCH: {} · {} TRACKS",
            query.to_uppercase(),
            self.list.len()
        );
        self.status = self.list_title.clone();
        self.searching = false;
        if let Some(results) = self.search_results.as_mut() {
            results.loading_more = false;
        }
    }

    pub(crate) fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.volume > 0.0 {
            self.saved_volume = self.volume;
        }
        if let Some(audio) = &self.audio {
            audio.set_volume(self.volume);
        }
    }

    pub(crate) fn toggle_mute(&mut self) {
        if self.volume > 0.0 {
            self.set_volume(0.0);
        } else {
            self.set_volume(self.saved_volume.max(0.5));
        }
    }

    pub(crate) fn play_index(&mut self, index: usize) {
        let Some(track) = self.list.get(index).cloned() else {
            return;
        };
        self.selection = Some(index);
        self.scroll_to_selection = Some(index);
        self.current = Some(track.clone());
        self.lyrics = None;
        self.lyrics_track = Some(track.id.to_string());
        self.load_lyrics(&track);
        self.buffering = true;
        self.playing = false;
        self.status = String::from("BUFFERING");

        if let Some(audio) = &self.audio {
            audio.stop();
        }

        let client = self.client.clone();
        let tx = self.tx.clone();
        let track_name = track.title.clone();
        self.rt.spawn(async move {
            let quality = DownloadQuality::Lossless;
            let info = match client.file_info(&track.id, quality).await {
                Ok(info) => info,
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load \"{track_name}\": {error}"
                    )));
                    return;
                }
            };
            let Some(url) = info.stream_url().map(str::to_string) else {
                let _ = tx.send(BgMsg::Error(format!(
                    "No playable stream for \"{track_name}\""
                )));
                return;
            };
            let bytes = match client
                .http()
                .get(url)
                .send()
                .await
                .and_then(|response| response.error_for_status())
            {
                Ok(response) => match response.bytes().await {
                    Ok(bytes) => bytes.to_vec(),
                    Err(error) => {
                        let _ = tx.send(BgMsg::Error(format!(
                            "Could not download \"{track_name}\": {error}"
                        )));
                        return;
                    }
                },
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not download \"{track_name}\": {error}"
                    )));
                    return;
                }
            };
            let codec = format!(
                "{} {} KBPS",
                info.codec.clone().unwrap_or_else(|| String::from("MP3")),
                info.bitrate.unwrap_or(0)
            )
            .to_uppercase();
            let _ = tx.send(BgMsg::Audio { bytes, codec });
        });
    }

    pub(crate) fn next_track(&mut self) {
        if self.list.is_empty() {
            return;
        }
        let index = match self.selection {
            Some(index) if self.shuffle => pseudo_random(self.list.len(), index),
            Some(index) => {
                if index + 1 >= self.list.len() {
                    if self.repeat == RepeatMode::Playlist {
                        0
                    } else if self.wave_loading && self.wave_active {
                        self.wave_waiting = true;
                        self.status = String::from("LOADING MY WAVE");
                        return;
                    } else {
                        self.status = String::from("END OF LIST");
                        return;
                    }
                } else {
                    index + 1
                }
            }
            None => 0,
        };
        self.play_index(index);
    }

    pub(crate) fn prev_track(&mut self) {
        if self.list.is_empty() {
            return;
        }
        let index = match self.selection {
            Some(0) => 0,
            Some(index) => index - 1,
            None => 0,
        };
        self.play_index(index);
    }

    pub(crate) fn handle_messages(&mut self) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                BgMsg::Account(name) => {
                    self.account = Some(name);
                    self.status = String::from("READY");
                }
                BgMsg::Library { liked, playlists, albums, artists, podcasts } => {
                    self.liked = liked;
                    self.playlists = playlists;
                    self.albums = albums;
                    self.artists = artists;
                    self.podcasts = podcasts;
                    if self.node == Node::Liked {
                        self.list = self.liked.clone();
                        self.list_title = format!("LIKED TRACKS · {} TRACKS", self.list.len());
                    }
                    self.status = format!(
                        "{} LIKED · {} LISTS",
                        self.liked.len(),
                        self.playlists.len()
                    );
                    self.library_loading = false;
                    if self.autoplay && !self.list.is_empty() {
                        self.autoplay = false;
                        self.volume = 0.0;
                        self.play_index(0);
                    }
                }
                BgMsg::List { title, tracks } => {
                    self.list = tracks;
                    self.selection = None;
                    self.list_title = title;
                    self.searching = false;
                    self.status = self.list_title.clone();
                    self.reset_wave();
                }
                BgMsg::Wave { tracks } => {
                    self.list = tracks;
                    self.selection = None;
                    self.list_title = format!("MY WAVE · {} TRACKS", self.list.len());
                    self.searching = false;
                    self.status = self.list_title.clone();
                    self.reset_wave();
                    self.wave_active = true;
                }
                BgMsg::WaveAppend { queue, tracks } => {
                    if self.wave_queue.as_deref() == Some(queue.as_str()) {
                        self.wave_loading = false;
                        if self.wave_active && self.node == Node::MyWave {
                            let added = append_unique(&mut self.list, tracks, |track| {
                                track.id.to_string()
                            });
                            self.list_title = format!("MY WAVE · {} TRACKS", self.list.len());
                            self.status = if added > 0 {
                                self.list_title.clone()
                            } else {
                                String::from("MY WAVE · NO NEW TRACKS")
                            };
                            if self.wave_waiting {
                                self.wave_waiting = false;
                                if added > 0 {
                                    self.next_track();
                                }
                            }
                        }
                    }
                }
                BgMsg::WaveError { queue, error } => {
                    if self.wave_queue.as_deref() == Some(queue.as_str()) {
                        self.wave_loading = false;
                        self.wave_queue = None;
                        self.wave_waiting = false;
                        self.notify_error(error);
                    }
                }
                BgMsg::SearchPage { query, page, result } => {
                    self.apply_search_page(query, page, result);
                }
                BgMsg::SearchError { query, error } => {
                    self.searching = false;
                    if let Some(results) = self.search_results.as_mut().filter(|r| r.query == query) {
                        results.loading_more = false;
                    }
                    self.notify_error(error);
                }
                BgMsg::Lyrics { track_id, text } => {
                    if self.current.as_ref().map(|t| t.id.to_string()).as_deref() == Some(track_id.as_str()) {
                        self.lyrics = Some(text);
                        self.lyrics_track = Some(track_id);
                    }
                }
                BgMsg::Audio { bytes, codec } => {
                    self.quality_label = codec;
                    let mut audio_error = None;
                    match &mut self.audio {
                        Some(audio) => match audio.play_bytes(bytes) {
                            Ok(()) => {
                                audio.set_volume(self.volume);
                                self.buffering = false;
                                self.playing = true;
                                self.status = String::from("PLAYING");
                            }
                            Err(error) => {
                                self.buffering = false;
                                audio_error = Some(format!("Cannot play audio: {error}"));
                            }
                        },
                        None => {
                            self.buffering = false;
                            audio_error = Some(String::from("No audio output device found"));
                        }
                    }
                    if let Some(message) = audio_error {
                        self.notify_error(message);
                    }
                }
                BgMsg::AuthCode {
                    gen,
                    user_code,
                    url,
                    expires_in,
                } => {
                    if let Some(signin) = self.signin.as_mut().filter(|signin| signin.gen == gen) {
                        signin.user_code = Some(user_code);
                        signin.url = Some(url);
                        signin.deadline =
                            Some(Instant::now() + Duration::from_secs(expires_in.max(60)));
                        self.status = String::from("SIGN IN · WAITING FOR CONFIRMATION");
                    }
                }
                BgMsg::SignedIn { gen, token, name } => {
                    if self.signin.as_ref().map(|signin| signin.gen) == Some(gen) {
                        self.finish_sign_in(token, name);
                    }
                }
                BgMsg::AuthFailed { gen, msg } => {
                    if let Some(signin) = self.signin.as_mut().filter(|signin| signin.gen == gen) {
                        signin.error = Some(msg.clone());
                        self.status = String::from("SIGN IN FAILED");
                        self.notify_error(format!("Sign in failed: {msg}"));
                    }
                }
                BgMsg::Error(error) => {
                    self.buffering = false;
                    self.searching = false;
                    self.library_loading = false;
                    self.notify_error(error);
                }
            }
        }
    }
}


impl App {
    pub(crate) fn select_node(&mut self, node: Node) {
        self.reset_wave();
        match &node {
            Node::MyWave => {
                self.load_wave();
                self.status = String::from("LOADING MY WAVE");
            }
            Node::Liked => {
                self.list = self.liked.clone();
                self.list_title = format!("LIKED TRACKS · {} TRACKS", self.list.len());
                self.status = self.list_title.clone();
            }
            Node::Playlist { kind, title } => {
                self.load_playlist(kind.clone(), title.clone());
                self.status = String::from("LOADING PLAYLIST");
            }
            Node::Album { id, title } => {
                self.load_album(id.clone(), title.clone());
                self.status = String::from("LOADING ALBUM");
            }
            Node::Artist { id, name } => {
                self.load_artist(id.clone(), name.clone());
                self.status = String::from("LOADING ARTIST");
            }
            Node::Podcast { id, title } => {
                self.load_album(id.clone(), title.clone());
                self.status = String::from("LOADING PODCAST");
            }
            Node::SearchTracks | Node::SearchEpisodes => {
                if let Some(results) = &self.search_results {
                    self.list = match node {
                        Node::SearchEpisodes => results.episodes.clone(),
                        _ => results.tracks.clone(),
                    };
                    let kind = if matches!(node, Node::SearchEpisodes) {
                        "EPISODES"
                    } else {
                        "TRACKS"
                    };
                    self.list_title = format!(
                        "SEARCH: {} · {} {kind}",
                        results.query.to_uppercase(),
                        self.list.len()
                    );
                    self.status = self.list_title.clone();
                }
            }
        }
        self.node = node;
        self.selection = None;
    }

    /// Clear the rotor request state without touching the current track list.
    fn reset_wave(&mut self) {
        self.wave_active = false;
        self.wave_loading = false;
        self.wave_queue = None;
        self.wave_waiting = false;
    }

    /// My Wave: the personal rotor station.
    pub(crate) fn load_wave(&self) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            match client.rotor_tracks("user:onyourwave", None).await {
                Ok(sequence) => {
                    let tracks: Vec<Track> = sequence.tracks().cloned().collect();
                    let _ = tx.send(BgMsg::Wave { tracks });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::Error(format!(
                        "Could not load My Wave: {error}"
                    )));
                }
            }
        });
    }

    /// Fetch the next My Wave batch using the last loaded track as `queue`.
    fn load_wave_more(&mut self) {
        let Some(queue) = self.list.last().map(|track| track.id.to_string()) else {
            return;
        };
        if self.wave_loading || self.wave_queue.as_deref() == Some(queue.as_str()) {
            return;
        }
        self.wave_loading = true;
        self.wave_queue = Some(queue.clone());
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            match client.rotor_tracks("user:onyourwave", Some(&queue)).await {
                Ok(sequence) => {
                    let tracks: Vec<Track> = sequence.tracks().cloned().collect();
                    let _ = tx.send(BgMsg::WaveAppend { queue, tracks });
                }
                Err(error) => {
                    let _ = tx.send(BgMsg::WaveError {
                        queue,
                        error: format!("Could not load more My Wave tracks: {error}"),
                    });
                }
            }
        });
    }

    /// My Wave keeps growing in the background as the queue runs low.
    pub(crate) fn maybe_extend_wave(&mut self) {
        if !self.wave_active || self.node != Node::MyWave || self.wave_loading {
            return;
        }
        if buffer_low(self.list.len(), self.selection, self.wave_prefetch) {
            self.load_wave_more();
        }
    }
}

/// The results of one search page, split by category.
struct SearchGroups {
    tracks: Vec<Track>,
    episodes: Vec<Track>,
    artists: Vec<ym_api::Artist>,
    albums: Vec<ym_api::Album>,
    playlists: Vec<ym_api::Playlist>,
    podcasts: Vec<ym_api::Album>,
}

fn section_items<T: Clone>(section: Option<&ym_api::SearchSection<T>>) -> Vec<T> {
    section.map(|s| s.results.clone()).unwrap_or_default()
}

impl SearchGroups {
    fn from_result(result: &ym_api::SearchResult) -> Self {
        Self {
            tracks: section_items(result.tracks.as_ref()),
            episodes: section_items(result.podcast_episodes.as_ref()),
            artists: section_items(result.artists.as_ref()),
            albums: section_items(result.albums.as_ref()),
            playlists: section_items(result.playlists.as_ref()),
            podcasts: section_items(result.podcasts.as_ref()),
        }
    }

    fn any(&self) -> bool {
        !self.tracks.is_empty()
            || !self.episodes.is_empty()
            || !self.artists.is_empty()
            || !self.albums.is_empty()
            || !self.playlists.is_empty()
            || !self.podcasts.is_empty()
    }

    fn merge_into(self, results: &mut SearchResults) {
        append_unique(&mut results.tracks, self.tracks, |track| {
            track.id.to_string()
        });
        append_unique(&mut results.episodes, self.episodes, |track| {
            track.id.to_string()
        });
        append_unique(&mut results.artists, self.artists, |artist| {
            artist.id.as_ref().map(|id| id.to_string()).unwrap_or_else(|| artist.name.clone())
        });
        append_unique(&mut results.albums, self.albums, |album| album.id.to_string());
        append_unique(&mut results.podcasts, self.podcasts, |album| album.id.to_string());
        append_unique(&mut results.playlists, self.playlists, |playlist| {
            let kind = playlist.kind.as_ref().map(|id| id.to_string()).unwrap_or_default();
            (kind, playlist.playlist_uuid.clone().unwrap_or_default())
        });
    }
}

/// Extend `list` with items whose key is not already present.
/// Returns how many items were added.
fn append_unique<T, K>(list: &mut Vec<T>, incoming: Vec<T>, key: impl Fn(&T) -> K) -> usize
where
    K: Eq + std::hash::Hash,
{
    let mut known: HashSet<K> = list.iter().map(&key).collect();
    let mut added = 0;
    for item in incoming {
        if known.insert(key(&item)) {
            list.push(item);
            added += 1;
        }
    }
    added
}

fn buffer_low(list_len: usize, selection: Option<usize>, margin: usize) -> bool {
    let remaining = selection
        .map(|index| list_len.saturating_sub(index + 1))
        .unwrap_or(list_len);
    remaining <= margin
}


impl App {
    pub(crate) fn toggle_playback(&mut self) {
        if let Some(audio) = &self.audio {
            if self.buffering {
                return;
            }
            if self.playing {
                audio.pause();
                self.playing = false;
                self.status = String::from("PAUSED");
            } else if self.current.is_some() && !audio.finished() {
                audio.play();
                self.playing = true;
                self.status = String::from("PLAYING");
            } else if self.selection.is_some() {
                let index = self.selection.unwrap_or(0);
                self.play_index(index);
            } else if !self.list.is_empty() {
                self.play_index(0);
            }
        }
    }
}

impl App {
    pub(crate) fn load_lyrics(&self, track: &Track) {
        let id = track.id.to_string();
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            if let Ok(supplement) = client.track_supplement(&id).await {
                if let Some(lyrics) = supplement.lyrics {
                    if let Some(text) = lyrics.full_lyrics {
                        let _ = tx.send(BgMsg::Lyrics { track_id: id, text });
                    }
                }
            }
        });
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let repeat = match self.repeat {
            RepeatMode::Off => "Off",
            RepeatMode::Playlist => "Playlist",
            RepeatMode::Track => "Track",
        };
        save_session(self.volume, self.shuffle, repeat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str) -> Track {
        Track {
            id: ym_api::YandexId::new(id),
            ..Default::default()
        }
    }

    #[test]
    fn wave_append_skips_duplicate_tracks() {
        let mut list = vec![track("1"), track("2")];
        let added = append_unique(
            &mut list,
            vec![track("2"), track("3"), track("3"), track("4")],
            |t| t.id.to_string(),
        );
        assert_eq!(added, 2);
        assert_eq!(
            list.iter().map(|t| t.id.to_string()).collect::<Vec<_>>(),
            ["1", "2", "3", "4"]
        );
    }

    #[test]
    fn buffer_prefetches_when_running_low() {
        let margin = DEFAULT_WAVE_PREFETCH;
        assert!(buffer_low(5, None, margin));
        assert!(buffer_low(5, Some(0), margin));
        assert!(!buffer_low(20, Some(0), margin));
        assert!(buffer_low(20, Some(10), margin));
        assert!(!buffer_low(20, Some(8), margin));
    }

    fn section<T>(items: Vec<T>) -> ym_api::SearchSection<T> {
        ym_api::SearchSection {
            total: None,
            per_page: None,
            pager: None,
            results: items,
        }
    }

    #[test]
    fn search_results_collect_all_groups_and_append_new_pages() {
        let album = |id: &str| ym_api::Album {
            id: ym_api::YandexId::new(id),
            ..Default::default()
        };
        let artist = |id: &str, name: &str| ym_api::Artist {
            id: Some(ym_api::YandexId::new(id)),
            name: name.to_string(),
            ..Default::default()
        };

        let first = ym_api::SearchResult {
            tracks: Some(section(vec![track("1"), track("2")])),
            artists: Some(section(vec![artist("a", "Metallica")])),
            albums: Some(section(vec![album("al1")])),
            playlists: None,
            podcasts: Some(section(vec![album("pod1")])),
            podcast_episodes: Some(section(vec![track("e1")])),
            ..Default::default()
        };
        let second = ym_api::SearchResult {
            tracks: Some(section(vec![track("2"), track("3")])),
            podcasts: Some(section(vec![album("pod2")])),
            ..Default::default()
        };

        let mut results = SearchResults::default();
        let first_groups = SearchGroups::from_result(&first);
        assert!(first_groups.any());
        first_groups.merge_into(&mut results);
        SearchGroups::from_result(&second).merge_into(&mut results);

        assert_eq!(results.tracks.len(), 3);
        assert_eq!(results.artists.len(), 1);
        assert_eq!(results.albums.len(), 1);
        assert_eq!(results.podcasts.len(), 2);
        assert_eq!(results.episodes.len(), 1);
    }
}
