use std::time::Duration;

pub(crate) fn pseudo_random(len: usize, seed: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos() as usize)
        .unwrap_or(0);
    let index = (seed + nanos) % len;
    if index == seed {
        (index + 1) % len
    } else {
        index
    }
}

pub(crate) fn format_time(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub(crate) fn shorten(text: &str, limit: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= limit {
        text.to_string()
    } else {
        let mut out: String = chars.iter().take(limit.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Open a web page in the system browser. Errors are ignored on purpose.
pub(crate) fn open_browser(url: &str) {
    if std::env::var_os("YM_NO_BROWSER").is_some() {
        return;
    }
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(target_os = "windows")]
    let program = "cmd";
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let program = "xdg-open";

    let mut command = std::process::Command::new(program);
    if cfg!(target_os = "windows") {
        command.args(["/C", "start", "", url]);
    } else {
        command.arg(url);
    }
    let _ = command.spawn();
}

/// Put the token in `.env.local`, keep other lines, restrict the file.
pub(crate) fn save_dotenv_token(token: &str) -> std::io::Result<()> {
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
    Ok(())
}

/// Remove the saved token, so the next start is signed out.
pub(crate) fn clear_dotenv_token() -> std::io::Result<()> {
    let path = ".env.local";
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(());
    };
    if !text.lines().any(|line| line.starts_with("YM_TOKEN=")) {
        return Ok(());
    }
    let mut content = String::new();
    for line in text.lines() {
        if line.starts_with("YM_TOKEN=") {
            continue;
        }
        content.push_str(line);
        content.push('\n');
    }
    std::fs::write(path, content)
}

pub(crate) fn token_from_dotenv() -> Option<String> {
    [".env.local", ".env"].iter().find_map(|path| {
        std::fs::read_to_string(path)
            .ok()
            .as_deref()
            .and_then(|text| parse_dotenv("YM_TOKEN", text))
    })
}

pub(crate) fn parse_dotenv(key: &str, text: &str) -> Option<String> {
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

/// Where the app stores its own token, so no `.env` file is needed.
pub(crate) fn token_file_path() -> Option<std::path::PathBuf> {
    let base = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()?;
    Some(
        std::path::PathBuf::from(base)
            .join(".ym-desktop")
            .join("token"),
    )
}

pub(crate) fn save_token_file(token: &str) -> std::io::Result<()> {
    let path = token_file_path()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no home dir"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, token)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub(crate) fn clear_token_file() -> std::io::Result<()> {
    if let Some(path) = token_file_path() {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

pub(crate) fn token_from_file() -> Option<String> {
    token_file_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| text.trim().to_string())
        .filter(|token| !token.is_empty())
}

pub(crate) fn session_path() -> Option<std::path::PathBuf> {
    let base = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()?;
    Some(
        std::path::PathBuf::from(base)
            .join(".ym-desktop")
            .join("session"),
    )
}

pub(crate) fn save_session(volume: f32, shuffle: bool, repeat: &str) {
    if let Some(path) = session_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(
            path,
            format!("volume={volume}\nshuffle={shuffle}\nrepeat={repeat}\n"),
        );
    }
}

pub(crate) fn session_value(key: &str) -> Option<String> {
    session_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| {
            for line in text.lines() {
                if let Some((name, value)) = line.split_once('=') {
                    if name.trim() == key {
                        return Some(value.trim().to_string());
                    }
                }
            }
            None
        })
}
