//! The app's own YouTube Music session: a Google sign-in window whose cookies
//! live in a private webview profile.
//!
//! YouTube rotates the session cookies while any browser uses them, which kills
//! every copy exported earlier. Here nobody else uses the session, and a hidden
//! page reopened from time to time lets YouTube rotate it and hands the fresh
//! cookies to rustypipe and yt-dlp.

use std::{path::PathBuf, time::Duration};

use mp_core::player::Player;
use mp_ytmusic::YtMusic;
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, webview::Cookie,
};
use tokio::time::sleep;

use crate::{CmdResult, err};

pub const LOGIN: &str = "yt-login";
const REFRESH: &str = "yt-refresh";
const HOME: &str = "https://music.youtube.com/";
const SIGN_IN: &str = "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fwww.youtube.com%2Fsignin%3Faction_handle_signin%3Dtrue%26app%3Ddesktop%26next%3Dhttps%253A%252F%252Fmusic.youtube.com%252F";
const REFRESH_EVERY: Duration = Duration::from_secs(60 * 60);
/// Time for the hidden page to load and rotate the cookies.
const SETTLE: Duration = Duration::from_secs(20);

fn dir(app: &AppHandle) -> CmdResult<PathBuf> {
    Ok(app.path().app_data_dir().map_err(err)?.join("ytmusic"))
}

/// Names the webview profile of the connected account; absent when the account
/// came from a cookies.txt or there is none.
fn marker(app: &AppHandle) -> CmdResult<PathBuf> {
    Ok(dir(app)?.join("own-session"))
}

fn profile(app: &AppHandle) -> Option<String> {
    std::fs::read_to_string(marker(app).ok()?).ok()
}

/// Every sign-in gets a new profile, so signing out is deleting a folder.
/// 16 characters, the size of a macOS data store id.
fn new_profile() -> String {
    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    format!("{:016x}", now.as_millis())
}

/// Delete the profiles of past or abandoned sign-ins. Windows keeps the files
/// of a just closed one locked; those go at the next start.
fn clean_profiles(app: &AppHandle) {
    let keep = profile(app).map(|p| format!("webview-{p}"));
    let Some(entries) = dir(app).ok().and_then(|d| std::fs::read_dir(d).ok()) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with("webview-") && Some(&name) != keep.as_ref() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

fn window(
    app: &AppHandle,
    label: &str,
    url: &str,
    visible: bool,
    profile: &str,
) -> CmdResult<WebviewWindow> {
    let data = dir(app)?.join(format!("webview-{profile}"));
    std::fs::create_dir_all(&data).map_err(err)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&data, PermissionsExt::from_mode(0o700)).map_err(err)?;
    }
    WebviewWindowBuilder::new(app, label, WebviewUrl::External(url.parse().map_err(err)?))
        .title("Conectar YouTube Music")
        .inner_size(520.0, 720.0)
        .visible(visible)
        .focused(visible)
        .skip_taskbar(!visible)
        .data_directory(data)
        // macOS ignores data_directory.
        .data_store_identifier(profile.as_bytes().try_into().map_err(err)?)
        .build()
        .map_err(err)
}

/// The youtube.com cookies as a Netscape cookies.txt; None when signed out.
fn cookies_txt(cookies: &[Cookie<'_>]) -> Option<String> {
    let mut txt = String::from("# Netscape HTTP Cookie File\n");
    let mut signed_in = 0;
    for c in cookies {
        if c.domain().map(|d| d.trim_start_matches('.')) != Some("youtube.com") {
            continue;
        }
        if matches!(c.name(), "SAPISID" | "LOGIN_INFO") {
            signed_in += 1;
        }
        txt += &format!(
            ".youtube.com\tTRUE\t{}\t{}\t{}\t{}\t{}\n",
            c.path().unwrap_or("/"),
            if c.secure() == Some(true) {
                "TRUE"
            } else {
                "FALSE"
            },
            c.expires_datetime().map_or(0, |t| t.unix_timestamp()),
            c.name(),
            c.value(),
        );
    }
    (signed_in == 2).then_some(txt)
}

async fn apply(app: &AppHandle, txt: &str) -> CmdResult {
    let yt = app.state::<YtMusic>();
    yt.login(txt).await.map_err(err)?;
    app.state::<Player>()
        .set_ytdl_cookies(yt.cookies_file().as_deref())
        .map_err(err)
}

/// Open the sign-in window and wait. False when the user closes it first.
#[tauri::command]
pub async fn yt_login_window(app: AppHandle) -> CmdResult<bool> {
    if let Some(w) = app.get_webview_window(LOGIN) {
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(false);
    }
    let id = new_profile();
    window(&app, LOGIN, SIGN_IN, true, &id)?;
    let mut failures = 0;
    loop {
        sleep(Duration::from_secs(1)).await;
        let Some(w) = app.get_webview_window(LOGIN) else {
            return Ok(false);
        };
        let at_home = w
            .url()
            .is_ok_and(|u| u.host_str() == Some("music.youtube.com"));
        if !at_home {
            continue;
        }
        let Some(txt) = w.cookies().ok().and_then(|c| cookies_txt(&c)) else {
            continue;
        };
        match apply(&app, &txt).await {
            Ok(()) => {
                let _ = w.destroy();
                std::fs::write(marker(&app)?, &id).map_err(err)?;
                return Ok(true);
            }
            Err(e) => {
                failures += 1;
                if failures == 5 {
                    let _ = w.destroy();
                    return Err(e);
                }
            }
        }
    }
}

/// Load YouTube Music out of sight so it rotates the cookies, then keep them.
async fn refresh(app: &AppHandle, id: &str) -> CmdResult {
    let w = window(app, REFRESH, HOME, false, id)?;
    sleep(SETTLE).await;
    let txt = w.cookies().map(|c| cookies_txt(&c));
    let _ = w.destroy();
    // The user may have disconnected or changed account meanwhile.
    if let Some(txt) = txt.map_err(err)?
        && profile(app).as_deref() == Some(id)
    {
        apply(app, &txt).await?;
        let _ = app.emit("yt-session", ());
    }
    Ok(())
}

pub fn spawn_refresh(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        clean_profiles(&app);
        loop {
            if let Some(id) = profile(&app)
                && let Err(e) = refresh(&app, &id).await
            {
                eprintln!("YouTube session refresh failed: {e}");
            }
            sleep(REFRESH_EVERY).await;
        }
    });
}

/// Drop the app's own session, if any, so it cannot come back by itself.
pub fn forget(app: &AppHandle) -> CmdResult {
    if profile(app).is_none() {
        return Ok(());
    }
    std::fs::remove_file(marker(app)?).map_err(err)?;
    if let Some(w) = app.get_webview_window(REFRESH) {
        let _ = w.destroy();
    }
    clean_profiles(app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_only_a_signed_in_youtube_session() {
        let c = |s: &'static str| Cookie::parse(s).unwrap();
        let mut jar = vec![
            c("SAPISID=a; Domain=.youtube.com; Path=/; Secure"),
            c("SID=google; Domain=.google.com; Path=/"),
        ];
        assert_eq!(cookies_txt(&jar), None);
        jar.push(c("LOGIN_INFO=b; Domain=youtube.com; Path=/"));
        let txt = cookies_txt(&jar).unwrap();
        assert!(txt.contains(".youtube.com\tTRUE\t/\tTRUE\t0\tSAPISID\ta\n"));
        assert!(txt.contains(".youtube.com\tTRUE\t/\tFALSE\t0\tLOGIN_INFO\tb\n"));
        assert!(!txt.contains("google"));
    }
}
