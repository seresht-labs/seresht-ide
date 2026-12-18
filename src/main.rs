#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]
mod work;
use rune::{
    AppSpec, Cx, El, Latest, ScrollSpec, TextEdit, Tx, col, el, oklch, row, text, text_input,
    tok::{self, type_},
};
use std::path::PathBuf;

struct Studio {
    root: PathBuf,
    dir: PathBuf,
    files: Vec<PathBuf>,
    file: Option<PathBuf>,
    base: String,
    code: TextEdit,
    prompt: TextEdit,
    status: String,
    worker: Latest<String>,
    busy: bool,
    answer: String,
    question: String,
}

impl Studio {
    fn new() -> Self {
        let root = std::env::args_os()
            .nth(1)
            .filter(|value| std::path::Path::new(value).is_dir())
            .or_else(|| std::env::var_os("SERESHT_ROOT"))
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap());
        let mut s = Self {
            dir: root.clone(),
            root: root.clone(),
            files: vec![],
            file: None,
            base: String::new(),
            code: TextEdit::new(""),
            prompt: TextEdit::new(""),
            status: String::new(),
            worker: Latest::default(),
            busy: false,
            answer: String::new(),
            question: String::new(),
        };
        s.open(root);
        let sample = s.root.join("example/main.rs");
        if sample.is_file()
            && s.files.iter().any(|p| p.ends_with("example"))
            && work::read(&sample).is_ok_and(|body| body == include_str!("../example/main.rs"))
        {
            s.open(sample)
        } else if let Some(p) = s.files.iter().find(|p| p.ends_with("README.md")).cloned() {
            s.open(p)
        }
        s
    }
    fn dirty(&self) -> bool {
        self.base != self.code.text
    }
    fn open(&mut self, path: PathBuf) {
        if path.is_dir() {
            match work::entries(&path) {
                Ok(files) => {
                    self.dir = path;
                    self.files = files;
                    self.status.clear()
                }
                Err(e) => self.status = e.to_string(),
            }
        } else if self.dirty() {
            self.status = "Save or discard your edits before switching files.".into()
        } else {
            match work::read(&path) {
                Ok(body) => {
                    self.code = TextEdit::new(body.as_str());
                    self.base = body;
                    self.file = Some(path);
                    self.status.clear()
                }
                Err(e) => self.status = e.to_string(),
            }
        }
    }
    fn save(&mut self) {
        if let Some(p) = &self.file {
            self.status = match work::save(p, &self.base, &self.code.text) {
                Ok(()) => {
                    self.base = self.code.text.clone();
                    "Saved".into()
                }
                Err(e) => e.to_string(),
            }
        }
    }
    fn ask(&mut self) {
        if self.busy || self.prompt.text.trim().is_empty() {
            return;
        }
        self.question = self.prompt.text.clone();
        let mut input = format!(
            "Answer the following programming question. Do not use tools or modify anything.\n{}",
            self.question
        );
        self.prompt.clear();
        if let Some(p) = &self.file {
            self.question = format!(
                "{}   /   {}",
                p.strip_prefix(&self.root).unwrap_or(p).display(),
                self.question
            );
            input.push_str(&format!(
                "\nSource for reference only ({}):\n{}",
                p.display(),
                self.code.text
            ));
        }
        self.busy = true;
        self.answer.clear();
        let root = self.root.clone();
        self.worker
            .request(input, move |question| work::ask(&root, question));
    }
}
fn view(s: &Studio, _: &mut Cx<Studio>) -> El {
    let t = tok::theme(true);
    let mint = oklch(0.84, 0.12, 165.0);
    let ink = oklch(0.19, 0.012, 257.0);
    let panel = oklch(0.225, 0.013, 257.0);
    let label = |v: &str| {
        text(v.to_owned())
            .font(type_::LABEL)
            .color(t.text_secondary)
    };
    let button = |key: &str, v: &str| {
        el().key(key.to_owned())
            .role("button")
            .label(v.to_owned())
            .focusable(true)
            .h(30.0)
            .center()
            .px(12.0)
            .radius(6.0)
            .fill(t.control_off)
            .child(text(v.to_owned()).font(type_::TITLE).color(t.text))
    };
    let project = s.root.file_name().unwrap_or_default().to_string_lossy();
    let header = row()
        .h(52.0)
        .w_full()
        .center_y()
        .gap(12.0)
        .px(18.0)
        .fill(panel)
        .child(text("S /").font(type_::TITLE.mono()).color(mint))
        .child(text("Seresht").font(type_::TITLE).color(t.text))
        .child(label(&format!("/    {project}")).grow(1.0))
        .child(label("AGENTIC IDE"));
    let mut tree = col().w_full().gap(3.0);
    if s.dir != s.root {
        tree = tree.child(button("up", "..   Parent").on_press(|s: &mut Studio| {
            if let Some(p) = s.dir.parent() {
                s.open(p.to_owned())
            }
        }));
    }
    for (i, p) in s.files.iter().enumerate() {
        let active = Some(p) == s.file.as_ref();
        let caption = format!(
            "{}{}",
            if p.is_dir() { "›   " } else { "    " },
            p.file_name().unwrap_or_default().to_string_lossy()
        );
        let path = p.clone();
        tree = tree.child(
            row()
                .key(format!("entry-{i}"))
                .role("button")
                .label(caption.clone())
                .focusable(true)
                .center_y()
                .w_full()
                .px(8.0)
                .py(7.0)
                .radius(5.0)
                .fill(if active { t.control_off } else { panel })
                .child(
                    text(caption)
                        .font(type_::BODY)
                        .color(if active { mint } else { t.text })
                        .grow(1.0),
                )
                .on_press(move |s: &mut Studio| s.open(path.clone())),
        );
    }
    let sidebar = col()
        .w(214.0)
        .h_full()
        .padding(12.0)
        .gap(12.0)
        .fill(panel)
        .child(
            row()
                .center_y()
                .w_full()
                .child(label("EXPLORER").grow(1.0))
                .child(
                    button("refresh", "Refresh").on_press(|s: &mut Studio| s.open(s.dir.clone())),
                ),
        )
        .child(label(
            &s.dir
                .strip_prefix(&s.root)
                .unwrap_or(&s.dir)
                .display()
                .to_string(),
        ))
        .child(
            col()
                .key("tree")
                .grow(1.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(tree),
        );
    let title = s
        .file
        .as_ref()
        .map(|p| p.strip_prefix(&s.root).unwrap_or(p).display().to_string())
        .unwrap_or_else(|| "Select a file".into());
    let bar = row()
        .h(48.0)
        .center_y()
        .px(14.0)
        .w_full()
        .gap(8.0)
        .child(
            text(format!("{}{}", if s.dirty() { "●   " } else { "" }, title))
                .font(type_::TITLE)
                .color(t.text)
                .grow(1.0),
        )
        .child(
            button("discard", "Discard")
                .disabled(!s.dirty())
                .on_press(|s: &mut Studio| {
                    s.code = TextEdit::new(s.base.as_str());
                    s.status.clear()
                }),
        )
        .child(
            button("save", "Save")
                .disabled(!s.dirty())
                .on_press(Studio::save),
        );
    let editor = text_input(&s.code, type_::BODY.mono())
        .key(format!("source-{title}"))
        .label("Source code")
        .color(t.text)
        .w_full()
        .min_h(400.0)
        .padding(18.0)
        .disabled(s.file.is_none())
        .return_inserts_newline(true)
        .on_edit(|s: &mut Studio| &mut s.code)
        .on_submit(|s: &mut Studio, _: &mut Tx| s.save());
    let center = col().grow(1.0).h_full().fill(ink).child(bar).child(
        col()
            .key(format!("document-{title}"))
            .grow(1.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(editor),
    );
    let agent = col()
        .w(338.0)
        .h_full()
        .fill(panel)
        .padding(16.0)
        .gap(14.0)
        .child(
            row()
                .center_y()
                .w_full()
                .child(text("Codex").font(type_::TITLE).color(mint).grow(1.0))
                .child(label("READ ONLY")),
        )
        .child(
            col()
                .key("response")
                .grow(1.0)
                .gap(16.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(
                    text(s.question.clone())
                        .wrap()
                        .font(type_::TITLE)
                        .color(mint)
                        .w_full(),
                )
                .child(
                    text(if s.busy {
                        "Working…".to_string()
                    } else if s.answer.is_empty() {
                        "Ask about a function, trace a bug or request a review.".to_string()
                    } else {
                        s.answer.clone()
                    })
                    .wrap()
                    .font(type_::BODY)
                    .color(t.text)
                    .w_full(),
                ),
        )
        .child(
            text_input(&s.prompt, type_::BODY)
                .key("prompt")
                .label("Ask Codex")
                .placeholder("Ask Codex…", t.text_secondary)
                .color(t.text)
                .min_h(90.0)
                .padding(12.0)
                .radius(8.0)
                .fill(ink)
                .w_full()
                .on_edit(|s: &mut Studio| &mut s.prompt)
                .on_submit(|s: &mut Studio, _: &mut Tx| s.ask()),
        )
        .child(
            label("Sends the active buffer including unsaved edits.")
                .wrap()
                .w_full(),
        )
        .child(
            button("ask", "Ask Codex")
                .fill(oklch(0.42, 0.085, 165.0))
                .disabled(s.busy || s.prompt.text.trim().is_empty())
                .on_press(Studio::ask),
        );
    col()
        .w_full()
        .h_full()
        .fill(t.separator)
        .gap(1.0)
        .child(header)
        .child(
            row()
                .grow(1.0)
                .w_full()
                .gap(1.0)
                .child(sidebar)
                .child(center)
                .child(agent),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .h(30.0)
                .px(16.0)
                .fill(panel)
                .child(label(&s.status).grow(1.0))
                .child(label(&format!(
                    "{} lines     /     UTF-8",
                    s.code.text.lines().count()
                ))),
        )
}
fn main() {
    let mut spec = AppSpec::new("Seresht", (1340.0, 850.0), Studio::new, view);
    spec.setup = Some(|s: &mut Studio, waker| s.worker.set_waker(waker));
    spec.poll = Some(|s: &mut Studio, _, _: &mut Tx| {
        let Some(answer) = s.worker.take() else {
            return false;
        };
        s.busy = false;
        s.answer = answer;
        true
    });
    rune::run(spec);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsaved_edits_survive_file_switch() {
        let mut state = Studio::new();
        state.code = TextEdit::new("edited");
        let before = state.file.clone();
        state.open(state.root.join("Cargo.toml"));
        assert_eq!(state.file, before);
        assert_eq!(state.code.text, "edited");
        assert!(state.status.contains("Save"));
    }

    #[test]
    fn renders_workspace() {
        let mut rt = rune::Runtime::new(
            Studio::new(),
            view,
            (1340., 850.),
            rune::Env {
                system_dark: true,
                scale: 1.,
            },
        );
        rt.frame(0.);
        for key in ["tree", "prompt", "ask", "save"] {
            assert!(rt.find(key).is_some(), "{key}");
        }
    }
}
