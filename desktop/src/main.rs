//! The PC game: both web games (../web), built into one Windows program and
//! shown in a window of their own (Windows' own WebView2). No internet needed,
//! and nothing to install. Saves and Best Runs are kept in %LOCALAPPDATA%\EFTD.
//!
//! `EFTD.exe --check report.txt` loads the games, plays a packed late round,
//! writes what it found (frames a second included) and closes. The build online
//! runs it twice, the second time to see that a save from the first is there.
#![windows_subsystem = "windows"]

use std::borrow::Cow;
use std::path::PathBuf;

use include_dir::{Dir, include_dir};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, Icon, WindowBuilder};
use wry::http::{Request, Response, header::CONTENT_TYPE};
use wry::{WebContext, WebViewBuilder};

static WEB: Dir = include_dir!("$CARGO_MANIFEST_DIR/../web");
const TITLE: &str = "Erin's First Tower Defence";

/// The game's Full Screen button: the page asks, this program makes the window full screen.
const PAGE: &str = include_str!("page.js");
const CHECK: &str = include_str!("check.js");

enum Msg {
    Full(bool),
    Check(String),
}

fn serve(req: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let mut path = req.uri().path().trim_start_matches('/').to_string();
    if path.is_empty() || path.ends_with('/') {
        path.push_str("index.html");
    }
    let Some(file) = WEB.get_file(&path) else {
        return Response::builder().status(404).body(Cow::Borrowed(&[][..])).unwrap();
    };
    let kind = match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("jpg") => "image/jpeg",
        Some("ttf") => "font/ttf",
        Some("wav") => "audio/wav",
        _ => "application/octet-stream",
    };
    let body: Cow<'static, [u8]> = if path == "2/index.html" {
        // the version shown in Settings, as the live site does
        let page = String::from_utf8_lossy(file.contents());
        let version = format!("const VERSION = \"{}\";", option_env!("EFTD_VERSION").unwrap_or("dev"));
        Cow::Owned(page.replace("const VERSION = \"dev\";", &version).into_bytes())
    } else {
        Cow::Borrowed(file.contents())
    };
    Response::builder().header(CONTENT_TYPE, kind).body(body).unwrap()
}

fn data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("EFTD")
}

#[cfg(windows)]
fn tell(text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: usize, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide(TITLE).as_ptr(), 0x10) };
}

#[cfg(not(windows))]
fn tell(text: &str) {
    eprintln!("{text}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let report = args.iter().position(|a| a == "--check").and_then(|i| args.get(i + 1)).cloned();

    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let icon = Icon::from_rgba(include_bytes!("../icon/window.rgba").to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title(TITLE)
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(1280.0, 720.0))
        .with_min_inner_size(LogicalSize::new(640.0, 360.0))
        .with_maximized(report.is_none())
        .build(&events)
        .expect("window");

    let proxy = events.create_proxy();
    let mut context = WebContext::new(Some(data_dir()));
    let mut script = PAGE.to_string();
    if report.is_some() {
        script.push_str(CHECK);
    }
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("eftd".into(), |_, req| serve(req))
        .with_initialization_script(script)
        .with_ipc_handler(move |req: Request<String>| {
            let msg = match req.body().as_str() {
                "full:1" => Msg::Full(true),
                "full:0" => Msg::Full(false),
                other => Msg::Check(other.to_string()),
            };
            let _ = proxy.send_event(msg);
        })
        // only the game's own pages, never the internet
        .with_navigation_handler(|url| url.starts_with("eftd:") || url.starts_with("http://eftd."))
        .with_hotkeys_zoom(false)
        .with_devtools(false)
        .with_autoplay(true)
        .with_url("eftd://localhost/index.html");
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder.with_browser_accelerator_keys(false).with_default_context_menus(false)
    };
    let webview = match builder.build(&window) {
        Ok(w) => w,
        Err(e) => {
            tell(&format!("The game couldn't start. It needs Microsoft Edge WebView2, which Windows 10 and 11 normally have.\n\n{e}"));
            return;
        }
    };

    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep = (&webview, &context);
        match event {
            Event::UserEvent(Msg::Full(on)) => window.set_fullscreen(on.then(|| Fullscreen::Borderless(None))),
            Event::UserEvent(Msg::Check(text)) => {
                if let Some(path) = &report {
                    let _ = std::fs::write(path, &text);
                    *flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            _ => {}
        }
    });
}
