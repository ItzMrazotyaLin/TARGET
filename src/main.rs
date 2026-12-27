#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod api;
mod app;
mod assets;
mod chat;
mod config;
mod events;
mod llm;
mod prompt;
mod sandbox;
mod sessions;
mod tokens;
mod tools;

use std::{net::TcpListener, time::Duration};

use anyhow::{Context, Result};

use crate::app::{log_line, AppState};

fn main() {
    if let Err(error) = run() {
        log_line(&format!("fatal: {error:#}"));
        show_error(&format!("TARGET не удалось запустить.\n\n{error:#}"));
    }
}

fn run() -> Result<()> {
    let state = AppState::load()?;

    let listener =
        TcpListener::bind("127.0.0.1:0").context("Unable to bind the local HTTP server")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let url = format!("http://127.0.0.1:{port}/");
    log_line(&format!("interface available at {url}"));

    let state_clone = state.clone();
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime,
            Err(error) => {
                log_line(&format!("unable to start the async runtime: {error}"));
                return;
            }
        };
        runtime.block_on(async move {
            let listener = match tokio::net::TcpListener::from_std(listener) {
                Ok(listener) => listener,
                Err(error) => {
                    log_line(&format!("unable to adopt the listener: {error}"));
                    return;
                }
            };
            if let Err(error) = axum::serve(listener, api::router(state_clone)).await {
                log_line(&format!("local server stopped: {error:#}"));
            }
        });
    });

    let mut ready = false;
    for _ in 0..120 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            ready = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    if !ready {
        log_line("local server did not report ready in time; continuing");
    }

    if let Err(error) = run_window(&url) {
        log_line(&format!(
            "unable to create the window: {error:#}; opening the system browser instead"
        ));
        open_browser(&url);
        std::thread::park();
    }

    Ok(())
}

fn run_window(url: &str) -> Result<()> {
    use tao::{
        dpi::LogicalSize,
        event::{Event, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        window::WindowBuilder,
    };

    let event_loop = EventLoop::new();
    let mut builder = WindowBuilder::new()
        .with_title("TARGET")
        .with_inner_size(LogicalSize::new(1380.0, 880.0))
        .with_min_inner_size(LogicalSize::new(980.0, 640.0));

    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::IconExtWindows;
        use tao::window::Icon;
        if let Ok(icon) = Icon::from_resource(1, None) {
            builder = builder.with_window_icon(Some(icon));
        }
    }

    let window = builder
        .build(&event_loop)
        .context("Unable to create the application window")?;

    let _webview = wry::WebViewBuilder::new()
        .with_url(url)
        .with_devtools(false)
        .build(&window)
        .context("Unable to create the WebView2 surface")?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

fn open_browser(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

fn show_error(message: &str) {
    let _ = rfd::MessageDialog::new()
        .set_title("TARGET")
        .set_description(message)
        .set_level(rfd::MessageLevel::Error)
        .show();
}
