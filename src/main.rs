use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyboardEnhancementFlags,
        PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use wikid::api::{self, NetworkCommand, NetworkEvent};
use wikid::app::App;
use wikid::ipc::WikiTarget;
use wikid::keybinds;
use wikid::mouse;
use wikid::ui;

// keep in sync with print_help(), README, man page and completions
const KNOWN_FLAGS: [&str; 3] = ["-r", "--random", "--ipc"];

fn restore_terminal() {
    let _ = wikid::graphics::kitty::clear_all_kitty_images(&mut io::stdout());
    let _ = disable_raw_mode();
    let _ = execute!(
        io::stdout(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        PopKeyboardEnhancementFlags
    );
    let _ = execute!(io::stdout(), crossterm::cursor::Show);
}

struct TerminalGuard {
    active: Arc<AtomicBool>,
}

impl TerminalGuard {
    fn new() -> Self {
        let active = Arc::new(AtomicBool::new(true));
        let panic_active = Arc::clone(&active);
        let original_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic_info| {
            if panic_active.swap(false, Ordering::SeqCst) {
                restore_terminal();
            }
            original_hook(panic_info);
        }));
        Self { active }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if self.active.swap(false, Ordering::SeqCst) {
            restore_terminal();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(cmd) = wikid::cli::parse_args(&args) {
        let result = wikid::cli::run(cmd);
        let errors = wikid::take_save_errors();
        if !errors.is_empty() {
            return Err(io::Error::other(errors.join("; ")).into());
        }
        return result;
    }
    if let Some(bad) = args
        .iter()
        .find(|a| a.starts_with('-') && !KNOWN_FLAGS.contains(&a.as_str()))
    {
        eprintln!("wikid: unknown option '{}'", bad);
        eprintln!("try 'wikid help' for usage");
        std::process::exit(2);
    }

    let open_random = args.iter().any(|a| a == "-r" || a == "--random");
    let ipc_only = args.iter().any(|a| a == "--ipc");
    let open_target = args
        .iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| a.as_str())
        .collect::<Vec<_>>();
    let open_target = match open_target.as_slice() {
        ["open", rest @ ..] if !rest.is_empty() => wikid::ipc::parse_wiki_target(&rest.join(" ")),
        [] => None,
        parts => wikid::ipc::parse_wiki_target(&parts.join(" ")),
    };

    if let Some(ref target) = open_target
        && wikid::ipc::try_send(&target.to_wire())
    {
        return Ok(());
    }
    if ipc_only {
        std::process::exit(1);
    }

    enable_raw_mode()?;
    let terminal_guard = TerminalGuard::new();
    let mut stdout = io::stdout();
    let _ = execute!(
        stdout,
        EnterAlternateScreen,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
    );

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (cmd_tx, cmd_rx) = mpsc::channel::<NetworkCommand>();
    let (ev_tx, ev_rx) = mpsc::channel::<NetworkEvent>();

    let worker = std::thread::spawn(move || {
        api::run_worker(cmd_rx, ev_tx);
    });

    let ipc_listener = wikid::ipc::start_listener();
    let ipc_rx = ipc_listener.as_ref().map(|(rx, _)| rx);

    let mut app = App::new(cmd_tx.clone());
    if let Some(target) = open_target {
        match target {
            WikiTarget::Article(t) => app.open_article(&t),
            WikiTarget::Search(q) => app.start_search(q),
        }
    } else if open_random {
        app.fetch_random_article();
    }
    if app.user_data.config.input.mouse_support {
        let _ = execute!(io::stdout(), EnableMouseCapture);
    }
    let run_res = run_app(&mut terminal, &mut app, &ev_rx, ipc_rx);

    drop(terminal_guard);

    drop(app);
    drop(cmd_tx);
    let _ = worker.join();

    let errors = wikid::take_save_errors();
    if !errors.is_empty() {
        return Err(io::Error::other(errors.join("; ")).into());
    }
    run_res
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    ev_rx: &mpsc::Receiver<NetworkEvent>,
    ipc_rx: Option<&mpsc::Receiver<String>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let tick_rate = Duration::from_millis(250);
    let mut last_tick = Instant::now();
    let mut mouse_capture_enabled = app.user_data.config.input.mouse_support;

    while app.running {
        app.check_config_sync();
        if let Some(message) = app.auth.poll() {
            app.set_status_message(message);
        }
        app.audio_player.poll_status();
        if app.audio_player.sleep_timer_expired {
            app.audio_player.sleep_timer_expired = false;
            app.set_status_message("sleep timer paused playback");
        }

        if app.user_data.config.input.mouse_support != mouse_capture_enabled {
            mouse_capture_enabled = app.user_data.config.input.mouse_support;
            if mouse_capture_enabled {
                let _ = execute!(io::stdout(), EnableMouseCapture);
            } else {
                let _ = execute!(io::stdout(), DisableMouseCapture);
            }
        }

        app.handle_dispatch_failures();
        while let Ok(ev) = ev_rx.try_recv() {
            app.handle_network_event(ev);
        }

        if let Some(rx) = ipc_rx {
            while let Ok(line) = rx.try_recv() {
                app.open_ipc_target(WikiTarget::from_wire(&line));
            }
        }

        let errors = wikid::take_save_errors();
        if !errors.is_empty() {
            app.set_status_message(errors.join("; "));
        }
        terminal.draw(|f| ui::draw(f, app))?;

        if app.graphics.pending_image_renders != app.graphics.last_kitty_render_tasks {
            let mut stdout = io::stdout();

            use crossterm::ExecutableCommand;
            use std::io::Write;

            let _ = stdout.execute(crossterm::cursor::SavePosition);

            if !app.graphics.pending_image_renders.is_empty() {
                let _ = wikid::graphics::kitty::clear_all_kitty_images(&mut stdout);
                for task in &app.graphics.pending_image_renders {
                    let _ = wikid::graphics::kitty::render_kitty_image_from_path(
                        &mut stdout,
                        wikid::graphics::kitty::KittyImageArgs {
                            path: &task.path,
                            screen_x: task.screen_x,
                            screen_y: task.screen_y,
                            cols: task.cols,
                            rows: task.rows,
                            crop_top_lines: task.crop_top_lines,
                            crop_bot_lines: task.crop_bot_lines,
                        },
                    );
                }
                app.graphics.has_active_kitty_images = true;
            } else if app.graphics.has_active_kitty_images {
                let _ = wikid::graphics::kitty::clear_all_kitty_images(&mut stdout);
                app.graphics.has_active_kitty_images = false;
            }

            let _ = stdout.execute(crossterm::cursor::RestorePosition);
            let _ = stdout.flush();

            app.graphics.last_kitty_render_tasks = app.graphics.pending_image_renders.clone();
        }
        app.graphics.pending_image_renders.clear();

        let has_loading = app.user_data.feed.is_fetching
            || app.audio_player.is_playing()
            || (app.modals.daily_feed_modal.is_some() && app.daily_feed_request.is_pending())
            || app
                .workspace
                .tabs
                .iter()
                .any(|t| t.panes.iter().any(|p| p.is_loading));
        let active_tick = if has_loading {
            Duration::from_millis(80)
        } else {
            tick_rate
        };

        let timeout = active_tick
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            let size = terminal.size()?;
            match event::read()? {
                Event::Key(key) if key.kind == event::KeyEventKind::Press => {
                    keybinds::handle_key_event(app, key, size.width, size.height);
                }
                Event::Mouse(mouse_event) if app.user_data.config.input.mouse_support => {
                    mouse::handle_mouse_event(app, mouse_event, size.width, size.height);
                }
                Event::Resize(_, _) => {
                    app.graphics.last_kitty_render_tasks.clear();
                    wikid::graphics::kitty::invalidate_kitty_cache();
                    let _ = terminal.clear();
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= active_tick {
            last_tick = Instant::now();
        }
    }

    Ok(())
}
