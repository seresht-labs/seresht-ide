#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]
mod agent;
mod session;
mod syntax;
mod ui;
mod work;
mod workspace;

use rune::{App, AppSpec, CloseResponse, FileDialogOptions, Key, KeyEvent, QuitResponse, Tx};
use workspace::{Action, Bar, Studio};

fn folder(s: &mut Studio, tx: &mut Tx) {
    if s.pending.is_some() {
        return;
    }
    tx.open_folder(
        FileDialogOptions {
            title: "Open a project folder".into(),
            ..Default::default()
        },
        |s: &mut Studio, result, tx| match result {
            Ok(Some(path)) => s.request(Action::Folder(path), tx),
            Ok(None) => {}
            Err(e) => s.status = e.to_string(),
        },
    )
}

fn keys(s: &mut Studio, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.pending.is_some() {
        if ev.key == Key::Escape {
            s.pending = None;
            return true;
        }
        return false;
    }
    match ev.key {
        Key::Command('s') => {
            s.save(false);
        }
        Key::Command('o') => folder(s, tx),
        Key::Command('p') => s.show(Bar::Quick, tx),
        Key::Command('n') => s.show(Bar::Create, tx),
        Key::Command('f') => s.show(Bar::Find, tx),
        Key::Command('w') if !s.tabs.is_empty() => s.request(Action::Close, tx),
        Key::Command('b') => s.explorer = !s.explorer,
        Key::Command('l') => {
            s.assistant = true;
            tx.focus_when_shown("prompt", false);
        }
        Key::Escape if s.bar != Bar::None => s.dismiss(tx),
        _ => return false,
    }
    true
}
fn main() {
    let mut spec = AppSpec::new("Seresht", (1376., 856.), Studio::new, ui::view);
    spec.min_size = Some((1080., 640.));
    spec.setup = Some(|s: &mut Studio, waker| {
        s.indexer.set_waker(waker.clone());
        s.worker.set_waker(waker);
    });
    spec.poll = Some(|s: &mut Studio, _, _: &mut Tx| s.poll());
    App::new(spec)
        .on_key_capture(keys)
        .on_close_request(|s, _| {
            if s.leaving() {
                CloseResponse::Close
            } else {
                CloseResponse::Defer
            }
        })
        .on_quit_request(|s, _| {
            if s.leaving() {
                QuitResponse::Quit
            } else {
                QuitResponse::Defer
            }
        })
        .run()
}
#[cfg(test)]
mod tests;
