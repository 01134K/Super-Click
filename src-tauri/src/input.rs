//! Connects the mouse event tap and the trackpad's finger count to the trigger, and the trigger's effects to
//! the ring window and the actions. The tap callback only updates the
//! trigger and queues its effects; a worker thread carries them out, so the
//! tap never waits on a window or a file tool.

use std::{
    sync::{mpsc, Mutex},
    thread,
    time::{Duration, Instant},
};

use super_click_core::{Action, Effect, Trigger};
use tauri::AppHandle;

use crate::{
    config_store,
    hud::{self, HudContent},
    ring,
};

/// How often a held trigger is checked for opening the ring.
const TICK: Duration = Duration::from_millis(10);

static TRIGGER: Mutex<Trigger> = Mutex::new(Trigger::new());

#[cfg(target_os = "macos")]
pub fn start(app: &AppHandle) {
    use super_click_macos::{event_tap, multitouch};

    match multitouch::start() {
        Ok(n) => eprintln!("multitouch: listening on {n} trackpad(s)"),
        Err(e) => eprintln!("multitouch: {e}"),
    }

    let (tx, rx) = mpsc::channel::<Effect>();

    {
        let tx = tx.clone();
        event_tap::start(move |input, at| {
            let config = config_store::current();
            let mut effects = Vec::new();
            let mut trigger = TRIGGER.lock().unwrap_or_else(|e| e.into_inner());
            trigger.set_stay_open(config.stay_open);
            let pass = !config.enabled || trigger.handle(input, at, Instant::now(), config.items.len(), &mut effects);
            for effect in effects {
                let _ = tx.send(effect);
            }
            pass
        });
    }

    thread::spawn(move || loop {
        thread::sleep(TICK);
        let config = config_store::current();
        event_tap::set_three_finger(config.enabled && config.three_finger_click);
        event_tap::set_trigger_button(config.mouse_button);
        let mut effects = Vec::new();
        {
            let mut trigger = TRIGGER.lock().unwrap_or_else(|e| e.into_inner());
            if config.enabled {
                trigger.tick(Instant::now(), Duration::from_millis(config.hold_ms.into()), &mut effects);
            } else {
                trigger.cancel(&mut effects);
            }
        }
        for effect in effects {
            let _ = tx.send(effect);
        }
    });

    let app = app.clone();
    thread::spawn(move || {
        for effect in rx {
            match effect {
                Effect::ReplayClick { button, at } => {
                    event_tap::post_button(button, true, at);
                    event_tap::post_button(button, false, at);
                }
                Effect::ReplayDown { button, at } => event_tap::post_button(button, true, at),
                Effect::Arm { center, remaining } => ring::arm(&app, center, remaining),
                Effect::Open(at) => ring::open(&app, at),
                Effect::Select(selected) => ring::select(&app, selected),
                Effect::Close => ring::close(&app),
                Effect::Run(index) => {
                    ring::close(&app);
                    run(&app, config_store::current().item(index).clone());
                }
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub fn start(_app: &AppHandle) {}

/// Runs a slice's action, reporting in the HUD. File tools first read the
/// Finder selection and run on their own thread, since they can take a while.
#[cfg(target_os = "macos")]
fn run(app: &AppHandle, action: Action) {
    use super_click_macos::{actions, files};

    if action == Action::None {
        return;
    }
    if !action.uses_selection() {
        actions::perform(&action);
        hud::show(app, HudContent::Action { action });
        return;
    }

    let app = app.clone();
    thread::spawn(move || {
        let error = |error| HudContent::Error { action: action.clone(), error };
        let paths = match files::finder_selection() {
            Ok(paths) => paths,
            Err(e) => return hud::show(&app, error(e)),
        };
        let count = paths.len();
        let done = |file: Option<&std::path::Path>| HudContent::Done {
            action: action.clone(),
            count,
            file: file.and_then(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned()),
        };
        let content = match action {
            Action::ImagesToPdf | Action::Compress => {
                hud::show(&app, HudContent::Working { action: action.clone(), count });
                let result =
                    if action == Action::Compress { files::compress(&paths) } else { files::images_to_pdf(&paths) };
                match result {
                    Ok(out) => {
                        files::reveal(&out);
                        done(Some(&out))
                    }
                    Err(e) => error(e),
                }
            }
            Action::CopyPath => match files::copy_paths(&paths) {
                Ok(()) => done(None),
                Err(e) => error(e),
            },
            Action::AirDrop => {
                // The sharing service needs the main thread; the result comes back here.
                let (tx, rx) = mpsc::channel();
                let sent = app.run_on_main_thread(move || {
                    let _ = tx.send(files::airdrop(&paths));
                });
                match sent.ok().and_then(|_| rx.recv().ok()) {
                    Some(Ok(())) => return,
                    Some(Err(e)) => error(e),
                    None => return,
                }
            }
            _ => return,
        };
        hud::show(&app, content);
    });
}
