use crate::{
    agent::{self, Cancel, Reply, Suggestion},
    session::{self, MAX_TABS, Session},
    work,
};
use rune::{Latest, TextEdit, Tx};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub struct Document {
    pub path: PathBuf,
    pub base: String,
    pub code: TextEdit,
    pub turns: Vec<(String, String)>,
    pub proposed: Option<(String, Suggestion)>,
    pub draft: TextEdit,
}
impl Document {
    pub fn dirty(&self) -> bool {
        self.base != self.code.text
    }
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    }
    pub fn key(&self) -> String {
        format!("code:{}", self.path.display())
    }
    pub fn apply(&mut self) -> Result<(), String> {
        let Some((original, patch)) = &self.proposed else {
            return Err("No pending edit".into());
        };
        if &self.code.text != original {
            return Err("The buffer changed. Request a fresh suggestion.".into());
        }
        self.code
            .set_selection(patch.start, patch.start + patch.before.len());
        self.code.insert(&patch.after);
        self.proposed = None;
        Ok(())
    }
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Bar {
    None,
    Find,
    Create,
    Quick,
}
pub enum Action {
    Close,
    Reload,
    Folder(PathBuf),
    Exit,
}
pub struct Job {
    pub path: PathBuf,
    pub source: String,
    pub question: String,
    pub propose: bool,
    pub cancel: Cancel,
}
pub struct Studio {
    pub root: PathBuf,
    pub dir: PathBuf,
    pub files: Vec<PathBuf>,
    pub tabs: Vec<Document>,
    pub active: usize,
    pub status: String,
    pub pending: Option<Action>,
    pub bar: Bar,
    pub query: TextEdit,
    pub replace: TextEdit,
    pub explorer: bool,
    pub assistant: bool,
    pub propose: bool,
    pub indexer: Latest<Vec<PathBuf>>,
    pub indexing: bool,
    pub index: Vec<PathBuf>,
    pub worker: Latest<Reply>,
    pub job: Option<Job>,
    pub cache: Option<PathBuf>,
    pub allow_exit: bool,
}
impl Studio {
    pub fn new() -> Self {
        let root = std::env::args_os()
            .nth(1)
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .or_else(|| {
                std::env::var_os("SERESHT_ROOT")
                    .map(PathBuf::from)
                    .filter(|p| p.is_dir())
            })
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        let root = if root.is_absolute() {
            root
        } else {
            std::env::current_dir().unwrap_or_default().join(root)
        };
        let cache = if cfg!(test) || std::env::args_os().any(|a| a == "--snap" || a == "--tree") {
            None
        } else {
            session::location(&root)
        };
        Self::at(root, cache)
    }
    pub fn at(root: PathBuf, cache: Option<PathBuf>) -> Self {
        let mut s = Self {
            root: root.clone(),
            dir: root,
            files: vec![],
            tabs: vec![],
            active: 0,
            status: String::new(),
            pending: None,
            bar: Bar::None,
            query: TextEdit::new(""),
            replace: TextEdit::new(""),
            explorer: true,
            assistant: true,
            propose: false,
            indexer: Latest::default(),
            indexing: false,
            index: vec![],
            worker: Latest::default(),
            job: None,
            cache,
            allow_exit: false,
        };
        s.restore();
        s
    }
    fn restore(&mut self) {
        self.refresh();
        if let Some(state) = self
            .cache
            .as_ref()
            .and_then(|p| session::load(p, &self.root))
        {
            for (path, offset) in state.tabs {
                if self.open(path) {
                    let code = &mut self.tabs[self.active].code;
                    let offset = code.text.floor_char_boundary(offset.min(code.text.len()));
                    code.set_caret(offset);
                }
            }
            self.active = state.active.min(self.tabs.len().saturating_sub(1));
        }
        if self.tabs.is_empty() {
            let sample = self.root.join("example/main.rs");
            if self.files.iter().any(|p| p.ends_with("example"))
                && work::read(&sample).is_ok_and(|v| v == include_str!("../example/main.rs"))
            {
                self.open(sample);
            } else if self.files.iter().any(|p| p.ends_with("README.md")) {
                self.open(self.root.join("README.md"));
            }
        }
    }
    pub fn remember(&self) {
        if let Some(path) = &self.cache {
            let state = Session {
                active: self.active,
                tabs: self
                    .tabs
                    .iter()
                    .map(|d| (d.path.clone(), d.code.focus))
                    .collect(),
            };
            let _ = session::write(path, &self.root, &state);
        }
    }
    pub fn current(&self) -> Option<&Document> {
        self.tabs.get(self.active)
    }
    pub fn dirty(&self) -> usize {
        self.tabs.iter().filter(|d| d.dirty()).count()
    }
    pub fn refresh(&mut self) {
        match work::entries(&self.dir) {
            Ok(files) => {
                self.files = files;
                self.status.clear()
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    pub fn open(&mut self, path: PathBuf) -> bool {
        self.status.clear();
        if path.is_dir() {
            match work::entries(&path) {
                Ok(files) => {
                    self.dir = path;
                    self.files = files
                }
                Err(e) => self.status = e.to_string(),
            }
            return false;
        }
        if let Some(i) = self.tabs.iter().position(|d| d.path == path) {
            self.active = i;
            return true;
        }
        if self.tabs.len() >= MAX_TABS {
            self.status = format!("Close a tab first · {MAX_TABS} open");
            return false;
        }
        match work::read(&path) {
            Ok(base) => {
                let mut code = TextEdit::new(base.as_str());
                code.set_caret(0);
                self.tabs.push(Document {
                    path,
                    base,
                    code,
                    turns: vec![],
                    draft: TextEdit::new(""),
                    proposed: None,
                });
                self.active = self.tabs.len() - 1;
                true
            }
            Err(e) => {
                self.status = e.to_string();
                false
            }
        }
    }
    pub fn focus(&self, tx: &mut Tx) {
        if let Some(d) = self.current() {
            tx.focus_when_shown(d.key(), false)
        }
    }
    pub fn dismiss(&mut self, tx: &mut Tx) {
        self.bar = Bar::None;
        self.focus(tx)
    }
    pub fn navigate(&mut self, path: PathBuf, tx: &mut Tx) {
        if self.open(path) {
            self.dismiss(tx)
        }
    }
    pub fn show(&mut self, bar: Bar, tx: &mut Tx) {
        if bar == Bar::Find && self.tabs.is_empty() {
            return;
        }
        self.status.clear();
        let selected = if bar == Bar::Find {
            self.current()
                .map(|d| d.code.selected())
                .unwrap_or_default()
        } else {
            ""
        };
        self.query = TextEdit::new(if selected.len() <= 256 && !selected.contains('\n') {
            selected
        } else {
            ""
        });
        self.replace = TextEdit::new("");
        self.bar = bar;
        if bar == Bar::Quick {
            self.index.clear();
            self.indexing = true;
            self.indexer.request(self.root.clone(), work::index);
        }
        tx.focus_when_shown("query", false);
    }
    pub fn matches(&self) -> Vec<&PathBuf> {
        let query = self.query.text.trim().to_lowercase().replace('\\', "/");
        self.index
            .iter()
            .filter(|p| {
                p.strip_prefix(&self.root)
                    .unwrap_or(p)
                    .to_string_lossy()
                    .to_lowercase()
                    .replace('\\', "/")
                    .contains(&query)
            })
            .take(40)
            .collect()
    }
    pub fn submit(&mut self, tx: &mut Tx) {
        match self.bar {
            Bar::Create => {
                if self.tabs.len() >= MAX_TABS {
                    self.status = "Close a tab first".into();
                    return;
                }
                match work::create(&self.dir, &self.query.text) {
                    Ok(p) => {
                        self.refresh();
                        self.navigate(p, tx)
                    }
                    Err(e) => self.status = e.to_string(),
                }
            }
            Bar::Quick => {
                if let Some(p) = self.matches().first() {
                    self.navigate((*p).clone(), tx)
                }
            }
            Bar::Find => self.find(false, tx),
            Bar::None => {}
        }
    }
    pub fn find(&mut self, previous: bool, tx: &mut Tx) {
        if self.query.text.is_empty() || self.tabs.is_empty() {
            return;
        }
        let code = &mut self.tabs[self.active].code;
        let (a, b) = code.range();
        let text = &code.text;
        let q = self.query.text.as_str();
        let at = if previous {
            text[..a].rfind(q).or_else(|| text.rfind(q))
        } else {
            text[b..].find(q).map(|i| i + b).or_else(|| text.find(q))
        };
        if let Some(i) = at {
            self.status = format!("Match · line {}", code.line_of_byte(i) + 1);
            code.set_selection(i, i + q.len());
            self.focus(tx);
        } else {
            self.status = "No matching text".into()
        }
    }
    pub fn replace_one(&mut self, tx: &mut Tx) {
        if let Some(d) = self.tabs.get_mut(self.active)
            && !self.query.text.is_empty()
            && d.code.selected() == self.query.text
        {
            d.code.insert(&self.replace.text);
        }
        self.find(false, tx)
    }
    pub fn save(&mut self, all: bool) -> bool {
        let mut saved = 0;
        for (i, d) in self.tabs.iter_mut().enumerate() {
            if (!all && i != self.active) || !d.dirty() {
                continue;
            }
            if let Err(e) = work::save(&d.path, &d.base, &d.code.text) {
                self.active = i;
                self.status = format!("{} · {e}", d.name());
                return false;
            }
            d.base.clone_from(&d.code.text);
            saved += 1;
        }
        self.status = match saved {
            0 => "No changes".into(),
            1 => "Saved".into(),
            n => format!("Saved {n} files"),
        };
        true
    }
    pub fn leaving(&mut self) -> bool {
        if !self.allow_exit && (self.dirty() > 0 || self.job.is_some()) {
            self.pending = Some(Action::Exit);
            return false;
        }
        self.remember();
        true
    }
    pub fn request(&mut self, action: Action, tx: &mut Tx) {
        let confirm = match &action {
            Action::Close | Action::Reload => self.current().is_some_and(|d| d.dirty()),
            _ => self.dirty() > 0 || self.job.is_some(),
        };
        self.pending = Some(action);
        if !confirm {
            self.resolve(false, tx)
        }
    }
    pub fn resolve(&mut self, save: bool, tx: &mut Tx) {
        let Some(action) = self.pending.take() else {
            return;
        };
        if save && !self.save(!matches!(action, Action::Close | Action::Reload)) {
            return;
        }
        self.bar = Bar::None;
        match action {
            Action::Exit => {
                self.cancel();
                self.allow_exit = true;
                self.remember();
                tx.close_window()
            }
            Action::Folder(root) => {
                if work::entries(&root).is_err() {
                    self.status = "Cannot open that folder".into();
                    return;
                }
                self.remember();
                self.cancel();
                self.job = None;
                self.tabs.clear();
                self.active = 0;
                self.dir = root.clone();
                self.root = root;
                self.index.clear();
                self.query.clear();
                self.replace.clear();
                self.cache = session::location(&self.root);
                self.restore();
            }
            Action::Reload => {
                if let Some(d) = self.tabs.get_mut(self.active) {
                    match work::read(&d.path) {
                        Ok(body) => {
                            d.code = TextEdit::new(body.as_str());
                            d.base = body;
                            d.proposed = None;
                            self.status = "Reloaded from disk".into()
                        }
                        Err(e) => self.status = e.to_string(),
                    }
                }
            }
            Action::Close => {
                if self.tabs.is_empty() {
                    return;
                }
                if self
                    .job
                    .as_ref()
                    .is_some_and(|j| j.path == self.tabs[self.active].path)
                {
                    self.cancel();
                    self.job = None
                }
                self.tabs.remove(self.active);
                self.active = self.active.min(self.tabs.len().saturating_sub(1));
                self.status.clear();
            }
        }
        self.focus(tx)
    }

    pub fn ask(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some(d) = self.tabs.get_mut(self.active) else {
            return;
        };
        let question = d.draft.text.trim().to_owned();
        if question.is_empty() {
            return;
        }
        if d.code.text.len() > 128 * 1024 {
            self.status = "Agent limit · 128 KiB per buffer".into();
            return;
        }
        let input = agent::prompt(
            &question,
            d.path.strip_prefix(&self.root).unwrap_or(&d.path),
            &d.code.text,
            self.propose,
        );
        let cancel = Arc::new(AtomicBool::new(false));
        self.job = Some(Job {
            path: d.path.clone(),
            source: d.code.text.clone(),
            question,
            propose: self.propose,
            cancel: cancel.clone(),
        });
        d.proposed = None;
        d.draft.clear();
        let root = self.root.clone();
        self.worker
            .request(input, move |prompt| agent::ask(&root, prompt, cancel));
    }
    pub fn cancel(&self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed)
        }
    }
    pub fn finish(&mut self, result: Reply) {
        let Some(job) = self.job.take() else { return };
        let Some(d) = self.tabs.iter_mut().find(|d| d.path == job.path) else {
            return;
        };
        let reply = match result {
            _ if job.cancel.load(Ordering::Relaxed) => "Cancelled".into(),
            Ok(value) if job.propose => match Suggestion::parse(&job.source, &value) {
                Ok(patch) => {
                    d.proposed = Some((job.source, patch));
                    "Review the proposed edit below.".into()
                }
                Err(e) => e,
            },
            Ok(value) => value,
            Err(e) => format!("Codex · {e}"),
        };
        if d.turns.len() >= 6 {
            d.turns.remove(0);
        }
        d.turns.push((job.question, reply));
    }
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(paths) = self.indexer.take() {
            self.indexing = false;
            self.index = paths;
            changed = true;
        }
        if let Some(reply) = self.worker.take() {
            self.finish(reply);
            changed = true
        }
        changed
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        self.cancel()
    }
}
