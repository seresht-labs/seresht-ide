use super::*;
use rune::{Env, Runtime, TextEdit};
use std::{fs, path::PathBuf, sync::Arc};
use workspace::Job;

struct Project(PathBuf);
impl Project {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("seresht-{}-{name}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a.rs"), "let x = 1;").unwrap();
        fs::write(root.join("درس.rs"), "سلام").unwrap();
        Self(root)
    }
    fn studio(&self) -> Studio {
        let mut s = Studio::at(self.0.clone(), None);
        s.open(self.0.join("a.rs"));
        s
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn runtime(s: Studio) -> Runtime<Studio> {
    let mut rt = Runtime::new(
        s,
        ui::view,
        (1376., 856.),
        Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    rt
}
fn click(rt: &mut Runtime<Studio>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("missing {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.02);
}
#[test]
fn independent_tabs_and_deliberate_close() {
    let p = Project::new("tabs");
    let mut s = p.studio();
    s.tabs[0].code.insert("// edited\n");
    s.open(p.0.join("درس.rs"));
    assert_eq!(s.dirty(), 1);
    let mut rt = runtime(s);
    for key in ["tree", "prompt", "send", "save", "tab-1"] {
        assert!(rt.find(key).is_some(), "{key}")
    }
    click(&mut rt, "tab-0");
    assert!(
        rt.state
            .current()
            .unwrap()
            .code
            .text
            .starts_with("// edited")
    );
    click(&mut rt, "close");
    assert!(rt.state.pending.is_some());
    click(&mut rt, "cancel");
    assert_eq!(rt.state.tabs.len(), 2);
    click(&mut rt, "save-all");
    assert_eq!(rt.state.dirty(), 0);
    assert!(
        fs::read_to_string(p.0.join("a.rs"))
            .unwrap()
            .starts_with("// edited")
    );
}
#[test]
fn conflict_keeps_edits_and_defers_exit() {
    let p = Project::new("conflict");
    let mut s = p.studio();
    s.tabs[0].code.insert("a");
    fs::write(p.0.join("a.rs"), "external").unwrap();
    assert!(!s.save(true));
    assert!(!s.leaving());
    assert!(matches!(s.pending, Some(Action::Exit)));
    assert_eq!(fs::read_to_string(p.0.join("a.rs")).unwrap(), "external");
}
#[test]
fn find_replace_round_trips_persian() {
    let p = Project::new("search");
    let mut s = p.studio();
    s.open(p.0.join("درس.rs"));
    s.bar = Bar::Find;
    s.query = TextEdit::new("سلام");
    s.replace = TextEdit::new("درود");
    let mut rt = runtime(s);
    click(&mut rt, "next");
    assert_eq!(rt.state.current().unwrap().code.selected(), "سلام");
    click(&mut rt, "replace");
    assert_eq!(rt.state.current().unwrap().code.text, "درود");
}
#[test]
fn reply_is_bound_to_original_document_and_requires_review() {
    let p = Project::new("review");
    let mut s = p.studio();
    s.job = Some(Job {
        path: s.tabs[0].path.clone(),
        source: s.tabs[0].base.clone(),
        question: "Update x".into(),
        propose: true,
        cancel: Arc::default(),
    });
    s.open(p.0.join("درس.rs"));
    s.finish(Ok(
        "<<<<<<< SEARCH\nlet x = 1;\n=======\nlet x = 2;\n>>>>>>> REPLACE".into(),
    ));
    assert!(s.tabs[1].turns.is_empty());
    assert_eq!(s.tabs[0].turns.len(), 1);
    assert_eq!(s.dirty(), 0);
    s.tabs[0].code.insert("changed");
    assert!(s.tabs[0].apply().is_err());
    s.tabs[0].code = TextEdit::new("let x = 1;");
    s.tabs[0].apply().unwrap();
    assert_eq!(s.tabs[0].code.text, "let x = 2;");
    assert_eq!(work::read(&p.0.join("a.rs")).unwrap(), "let x = 1;");
}
#[test]
fn restore_reopens_disk_content_and_cursor() {
    let p = Project::new("restore");
    let mut s = p.studio();
    s.cache = Some(p.0.join("session"));
    s.open(p.0.join("درس.rs"));
    s.tabs[1].code.set_caret("سل".len());
    assert!(s.leaving());
    let restored = Studio::at(p.0.clone(), s.cache.clone());
    assert_eq!(restored.tabs.len(), 2);
    assert_eq!(restored.active, 1);
    assert_eq!(restored.tabs[1].code.focus, 4);
}
