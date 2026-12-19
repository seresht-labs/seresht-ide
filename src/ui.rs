use crate::{
    folder, syntax,
    workspace::{Action, Bar, Studio},
};
use rune::{
    Color, Cx, El, ScrollSpec, TextStyle, Tx, col, el, oklch, row, text, text_input, tok::type_,
};
use std::path::Path;

fn bg() -> Color {
    oklch(0.184, 0.014, 258.)
}
fn panel() -> Color {
    oklch(0.215, 0.016, 258.)
}
fn raised() -> Color {
    oklch(0.278, 0.021, 259.)
}
fn edge() -> Color {
    oklch(0.32, 0.019, 255.)
}
fn fg() -> Color {
    oklch(0.94, 0.009, 240.)
}
fn muted() -> Color {
    oklch(0.74, 0.025, 250.)
}
fn mint() -> Color {
    oklch(0.84, 0.124, 165.)
}
fn amber() -> Color {
    oklch(0.83, 0.134, 70.)
}
fn blue() -> Color {
    oklch(0.81, 0.116, 230.)
}
fn accent() -> Color {
    oklch(0.34, 0.057, 175.)
}
fn small(value: impl Into<String>) -> El {
    text(value.into()).font(type_::LABEL).color(muted())
}
fn title(value: impl Into<String>) -> El {
    text(value.into()).font(type_::TITLE).color(fg())
}
fn label(value: impl Into<String>) -> El {
    text(value.into()).font(type_::SECTION).color(muted())
}
fn scroll(key: &str) -> El {
    col()
        .key(key.to_string())
        .grow(1.)
        .w_full()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
}
fn button(key: &str, value: &str) -> El {
    el().key(key.to_owned())
        .role("button")
        .focusable(true)
        .label(value.to_owned())
        .center()
        .px(10.)
        .h(30.)
        .radius(6.)
        .fill(raised())
        .hover_fill(edge())
        .child(title(value))
}
fn primary(key: &str, name: &str) -> El {
    el().key(key.to_owned())
        .role("button")
        .focusable(true)
        .label(name.to_owned())
        .center()
        .px(14.)
        .h(32.)
        .radius(6.)
        .fill(mint())
        .hover_fill(oklch(0.9, 0.11, 165.))
        .child(title(name).color(bg()))
}
fn short(name: &str, n: usize) -> String {
    if name.chars().count() <= n {
        name.into()
    } else {
        format!("{}…", name.chars().take(n - 1).collect::<String>())
    }
}
fn file_tag(path: &Path) -> El {
    let (tag, color) = match syntax::language(path) {
        "Rust" => ("RS", amber()),
        "TypeScript" => ("TS", blue()),
        "JavaScript" => ("JS", amber()),
        "Markdown" => ("M↓", blue()),
        "Python" => ("PY", mint()),
        "JSON" => ("{}", amber()),
        "TOML" => ("T", mint()),
        _ => ("·", muted()),
    };
    text(tag)
        .font(TextStyle::new(11., 650.).mono())
        .color(color)
        .w(19.)
}
fn header(s: &Studio) -> El {
    let logo = col()
        .gap(3.)
        .center()
        .child(el().w(20.).h(4.).radius(2.).fill(mint()))
        .child(el().w(12.).h(4.).radius(2.).fill(mint()))
        .child(el().w(20.).h(4.).radius(2.).fill(mint()));
    row()
        .w_full()
        .h(54.)
        .center_y()
        .gap(12.)
        .px(18.)
        .fill(panel())
        .child(logo)
        .child(text("Seresht").font(TextStyle::new(16., 650.)).color(fg()))
        .child(small("/"))
        .child(
            title(short(
                &s.root.file_name().unwrap_or_default().to_string_lossy(),
                30,
            ))
            .help(s.root.display().to_string()),
        )
        .child(
            button("folder", "Open folder")
                .help("Ctrl+O")
                .on_press(folder),
        )
        .child(el().grow(1.))
        .child(
            button("quick", "Search files       Ctrl+P")
                .w(230.)
                .on_press(|s: &mut Studio, tx: &mut Tx| s.show(Bar::Quick, tx)),
        )
        .child(el().grow(1.))
        .child(
            button(
                "explorer-toggle",
                if s.explorer {
                    "Hide files"
                } else {
                    "Show files"
                },
            )
            .help("Ctrl+B")
            .on_press(|s: &mut Studio| s.explorer = !s.explorer),
        )
        .child(
            button(
                "assistant-toggle",
                if s.assistant {
                    "Hide Codex"
                } else {
                    "Show Codex"
                },
            )
            .help("Ctrl+L")
            .on_press(|s: &mut Studio| s.assistant = !s.assistant),
        )
}
fn explorer(s: &Studio) -> El {
    let mut list = scroll("tree").gap(2.);
    if s.dir != s.root {
        list = list.child(
            button("up", "↑   Parent folder").on_press(|s: &mut Studio| {
                if let Some(dir) = s.dir.parent() {
                    s.open(dir.to_owned());
                }
            }),
        );
    }
    for (i, p) in s.files.iter().take(500).enumerate() {
        let selected = s.current().is_some_and(|d| d.path == *p);
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let marker = if p.is_dir() {
            title("›").color(blue()).w(19.)
        } else {
            file_tag(p)
        };
        let path = p.clone();
        list = list.child(
            row()
                .key(format!("entry-{i}"))
                .w_full()
                .center_y()
                .h(32.)
                .role("button")
                .focusable(true)
                .label(name.to_string())
                .help(p.display().to_string())
                .radius(5.)
                .px(10.)
                .gap(4.)
                .fill(if selected { accent() } else { panel() })
                .hover_fill(raised())
                .child(marker)
                .child(
                    text(short(&name, 20))
                        .font(type_::BODY)
                        .color(if selected { mint() } else { fg() })
                        .grow(1.),
                )
                .child(
                    small(if s.tabs.iter().any(|d| d.path == *p && d.dirty()) {
                        "●"
                    } else {
                        ""
                    })
                    .color(amber()),
                )
                .on_press(move |s: &mut Studio, tx: &mut Tx| s.navigate(path.clone(), tx)),
        );
    }
    if s.files.len() > 500 {
        list = list.child(small("Showing 500 · Ctrl+P for more"))
    }
    let mut tabs = col().w_full().gap(3.);
    for (i, doc) in s.tabs.iter().enumerate() {
        tabs = tabs.child(
            row()
                .key(format!("open-{i}"))
                .role("button")
                .focusable(true)
                .h(27.)
                .w_full()
                .center_y()
                .px(9.)
                .radius(4.)
                .hover_fill(raised())
                .help(doc.path.display().to_string())
                .label(doc.name())
                .child(
                    small(short(&doc.name(), 21))
                        .grow(1.)
                        .color(if s.active == i { mint() } else { muted() }),
                )
                .child(small(if doc.dirty() { "●" } else { "" }).color(amber()))
                .on_press(move |s: &mut Studio, tx: &mut Tx| {
                    s.active = i;
                    s.dismiss(tx)
                }),
        );
    }
    let dir = s.dir.strip_prefix(&s.root).unwrap_or(&s.dir);
    let mut side = col()
        .w(230.)
        .h_full()
        .fill(panel())
        .padding(12.)
        .gap(10.)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(4.)
                .child(label("EXPLORER").grow(1.))
                .child(
                    button("new", "+")
                        .help("New file · Ctrl+N")
                        .on_press(|s: &mut Studio, tx: &mut Tx| s.show(Bar::Create, tx)),
                )
                .child(button("refresh", "Refresh").on_press(Studio::refresh)),
        )
        .child(small(if dir.as_os_str().is_empty() {
            "Project root".to_owned()
        } else {
            short(&dir.display().to_string(), 26)
        }))
        .child(list);
    if !s.tabs.is_empty() {
        side = side
            .child(el().w_full().h(1.).fill(edge()))
            .child(label(format!("OPEN FILES    {}", s.tabs.len())))
            .child(
                col()
                    .h(s.tabs.len().min(5) as f32 * 30.)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(tabs),
            )
    }
    side
}
fn query(s: &Studio) -> El {
    let hint = match s.bar {
        Bar::Quick => "Search project paths",
        Bar::Create => "New file name",
        _ => "Find exact text",
    };
    let mut bar = row()
        .w_full()
        .center_y()
        .gap(6.)
        .padding(10.)
        .fill(panel())
        .child(
            text_input(&s.query, type_::BODY)
                .key("query")
                .label(hint)
                .single_line()
                .placeholder(hint, muted())
                .color(fg())
                .grow(1.)
                .h(34.)
                .px(9.)
                .radius(6.)
                .fill(bg())
                .on_edit(|s: &mut Studio| &mut s.query)
                .on_submit(Studio::submit),
        );
    match s.bar {
        Bar::Find => {
            let count = s
                .current()
                .filter(|_| !s.query.text.is_empty())
                .map_or(0, |d| d.code.text.matches(&s.query.text).count());
            bar = bar
                .child(small(count.to_string()))
                .child(
                    button("prev", "↑")
                        .help("Previous match")
                        .on_press(|s: &mut Studio, tx: &mut Tx| s.find(true, tx)),
                )
                .child(
                    button("next", "↓")
                        .help("Next match")
                        .on_press(|s: &mut Studio, tx: &mut Tx| s.find(false, tx)),
                )
                .child(
                    text_input(&s.replace, type_::BODY)
                        .key("replacement")
                        .label("Replacement")
                        .single_line()
                        .placeholder("Replace with", muted())
                        .color(fg())
                        .grow(1.)
                        .h(34.)
                        .px(9.)
                        .radius(6.)
                        .fill(bg())
                        .on_edit(|s: &mut Studio| &mut s.replace)
                        .on_submit(Studio::replace_one),
                )
                .child(button("replace", "Replace").on_press(Studio::replace_one));
        }
        Bar::Create => bar = bar.child(primary("create", "Create").on_press(Studio::submit)),
        _ => {}
    }
    bar.child(button("dismiss", "Esc").on_press(Studio::dismiss))
}
fn center(s: &Studio) -> El {
    let mut area = col().grow(1.).h_full().fill(bg());
    let mut tabs = row()
        .h(45.)
        .center_y()
        .w_full()
        .fill(panel())
        .gap(3.)
        .px(8.);
    let start = s
        .active
        .saturating_sub(1)
        .min(s.tabs.len().saturating_sub(3));
    for (i, d) in s.tabs.iter().enumerate().skip(start).take(3) {
        let selected = s.active == i;
        let mut tab = row()
            .grow(1.)
            .h(36.)
            .radius(6.)
            .px(9.)
            .gap(3.)
            .center_y()
            .fill(if selected { raised() } else { panel() });
        tab = tab.child(
            row()
                .key(format!("tab-{i}"))
                .grow(1.)
                .h_full()
                .center_y()
                .role("button")
                .focusable(true)
                .label(d.name())
                .help(d.path.display().to_string())
                .hover_fill(raised())
                .child(file_tag(&d.path))
                .child(small(short(&d.name(), 14)).grow(1.).color(if selected {
                    fg()
                } else {
                    muted()
                }))
                .child(small(if d.dirty() { "●" } else { "" }).color(amber()))
                .on_press(move |s: &mut Studio, tx: &mut Tx| {
                    s.active = i;
                    s.dismiss(tx)
                }),
        );
        if selected {
            tab = tab.child(
                button("close", "×")
                    .help("Close file · Ctrl+W")
                    .on_press(|s: &mut Studio, tx: &mut Tx| s.request(Action::Close, tx)),
            )
        }
        tabs = tabs.child(tab)
    }
    if s.tabs.len() < 3 {
        tabs = tabs.child(el().grow((3 - s.tabs.len()) as f32))
    }
    if !s.tabs.is_empty() {
        area = area.child(tabs)
    }
    if s.bar != Bar::None {
        area = area.child(query(s))
    }
    if s.bar == Bar::Quick {
        let mut results = scroll("results").padding(14.).gap(2.);
        let paths = s.matches();
        results = results.child(label(if s.indexing {
            "INDEXING…"
        } else if paths.is_empty() {
            "NO MATCHING FILES"
        } else {
            "PROJECT FILES  ·  ENTER OPENS FIRST MATCH"
        }));
        for (i, p) in paths.into_iter().enumerate() {
            let name = p.strip_prefix(&s.root).unwrap_or(p).display().to_string();
            let path = p.clone();
            results = results.child(
                row()
                    .key(format!("hit-{i}"))
                    .role("button")
                    .label(name.clone())
                    .focusable(true)
                    .w_full()
                    .px(12.)
                    .py(9.)
                    .radius(6.)
                    .fill(if i == 0 { accent() } else { bg() })
                    .hover_fill(raised())
                    .child(file_tag(p))
                    .child(title(name).grow(1.).wrap())
                    .on_press(move |s: &mut Studio, tx: &mut Tx| s.navigate(path.clone(), tx)),
            );
        }
        return area.child(results);
    }
    let Some(d) = s.current() else {
        return area.child(
            col()
                .grow(1.)
                .center()
                .gap(16.)
                .child(
                    text("Open a file to start")
                        .font(TextStyle::new(23., 600.))
                        .color(fg()),
                )
                .child(small(
                    "Ctrl+P   Find file       Ctrl+N   New file       Ctrl+O   Open folder",
                ))
                .child(primary("open-project", "Choose folder").on_press(folder)),
        );
    };
    let path = d
        .path
        .strip_prefix(&s.root)
        .unwrap_or(&d.path)
        .display()
        .to_string();
    let tools = row()
        .w_full()
        .center_y()
        .h(46.)
        .gap(6.)
        .px(14.)
        .child(small(short(&path, 29)).help(path).grow(1.))
        .child(
            button("find", "Find")
                .help("Ctrl+F")
                .on_press(|s: &mut Studio, tx: &mut Tx| s.show(Bar::Find, tx)),
        )
        .child(
            button("reload", "Reload")
                .on_press(|s: &mut Studio, tx: &mut Tx| s.request(Action::Reload, tx)),
        )
        .child(
            button("save-all", "Save all")
                .disabled(s.dirty() == 0)
                .on_press(|s: &mut Studio| {
                    s.save(true);
                }),
        )
        .child(
            primary("save", "Save")
                .disabled(!d.dirty())
                .help("Ctrl+S")
                .on_press(|s: &mut Studio| {
                    s.save(false);
                }),
        );
    let editor = text_input(&d.code, TextStyle::new(14., 400.).mono())
        .key(d.key())
        .label("Source code")
        .w_full()
        .min_h(500.)
        .padding(20.)
        .color(fg())
        .spans(syntax::spans(&d.path, &d.code.text))
        .line_home_end(true)
        .return_inserts_newline(true)
        .reveal_caret_on_focus(true)
        .on_edit(|s: &mut Studio| &mut s.tabs[s.active].code)
        .on_submit(|s: &mut Studio, _: &mut Tx| {
            s.save(false);
        });
    area.child(tools)
        .child(el().h(1.).w_full().fill(raised()))
        .child(scroll(&format!("page:{}", d.path.display())).child(editor))
}

fn assistant(s: &Studio) -> El {
    let mut side = col()
        .w(332.)
        .h_full()
        .padding(15.)
        .gap(14.)
        .fill(panel())
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.)
                .child(el().size(8., 8.).radius(4.).fill(if s.job.is_some() {
                    amber()
                } else {
                    mint()
                }))
                .child(title("Codex").grow(1.))
                .child(label("READ ONLY")),
        );
    let Some(doc) = s.current() else {
        return side.child(
            small("Open a file to ask about its contents.")
                .w_full()
                .wrap(),
        );
    };
    side = side.child(
        row()
            .gap(5.)
            .w_full()
            .child(
                button("ask-mode", "Ask")
                    .grow(1.)
                    .fill(if s.propose { raised() } else { accent() })
                    .on_press(|s: &mut Studio| s.propose = false),
            )
            .child(
                button("suggest-mode", "Suggest edit")
                    .grow(1.)
                    .fill(if s.propose { accent() } else { raised() })
                    .on_press(|s: &mut Studio| s.propose = true),
            ),
    );
    let mut thread = col()
        .key(format!("conversation:{}", doc.path.display()))
        .grow(1.)
        .w_full()
        .gap(14.)
        .scroll(ScrollSpec { stick_bottom: true });
    if doc.turns.is_empty() && s.job.is_none() {
        thread=thread.child(col().w_full().gap(10.).py(12.)
            .child(text(if s.propose{"Review before applying"}else{"Work with this file"}).font(TextStyle::new(17.,600.)).color(fg()))
            .child(text(if s.propose{"Describe one change. Review the original and suggested lines before editing your buffer."}else{"Start with a question or choose a prompt below. Each request is independent."}).font(type_::BODY).color(muted()).w_full().wrap()));
        let prompts = if s.propose {
            [
                ("Simplify", "Simplify one part without changing behavior."),
                ("Fix a bug", "Fix one correctness issue in this file."),
            ]
        } else {
            [
                (
                    "Explain this file",
                    "Explain this file and the important decisions in it.",
                ),
                (
                    "Review for bugs",
                    "Find the highest-impact bug in this file and show a failing example.",
                ),
            ]
        };
        for (i, (name, prompt)) in prompts.into_iter().enumerate() {
            thread = thread.child(button(&format!("starter-{i}"), name).w_full().on_press(
                move |s: &mut Studio, tx: &mut Tx| {
                    let draft = &mut s.tabs[s.active].draft;
                    draft.insert(prompt);
                    tx.focus("prompt", false)
                },
            ))
        }
    }
    for (i, (q, a)) in doc.turns.iter().enumerate() {
        let reply = a.clone();
        thread = thread
            .child(
                text(q.clone())
                    .font(type_::BODY)
                    .color(fg())
                    .w_full()
                    .padding(12.)
                    .radius(9.)
                    .fill(raised())
                    .wrap(),
            )
            .child(
                text(a.clone())
                    .font(type_::BODY)
                    .color(fg())
                    .w_full()
                    .wrap()
                    .selectable(true),
            )
            .child(
                row().w_full().child(
                    button(&format!("copy-{i}"), "Copy")
                        .on_press(move |_: &mut Studio, tx: &mut Tx| tx.copy(reply.clone())),
                ),
            );
    }
    if let Some((original, patch)) = &doc.proposed {
        let stale = original != &doc.code.text;
        thread = thread
            .child(label("ORIGINAL"))
            .child(
                text(patch.before.clone())
                    .font(type_::MONO_CAPTION.mono())
                    .w_full()
                    .wrap()
                    .color(oklch(0.83, 0.12, 24.))
                    .padding(10.)
                    .fill(bg())
                    .radius(6.),
            )
            .child(label("SUGGESTION"))
            .child(
                text(patch.after.clone())
                    .font(type_::MONO_CAPTION.mono())
                    .w_full()
                    .wrap()
                    .color(mint())
                    .padding(10.)
                    .fill(bg())
                    .radius(6.),
            );
        if stale {
            thread = thread.child(
                small("File changed. Ask again for a fresh edit.")
                    .color(amber())
                    .wrap()
                    .w_full(),
            )
        }
        thread = thread.child(
            row()
                .gap(8.)
                .child(
                    primary("apply", "Apply to buffer")
                        .disabled(stale)
                        .on_press(|s: &mut Studio| {
                            s.status = match s.tabs[s.active].apply() {
                                Ok(()) => "Applied · Save to write to disk".into(),
                                Err(e) => e,
                            }
                        }),
                )
                .child(
                    button("reject", "Reject")
                        .on_press(|s: &mut Studio| s.tabs[s.active].proposed = None),
                ),
        );
    }
    if let Some(job) = &s.job {
        if job.path == doc.path {
            thread = thread.child(title(job.question.clone()).w_full().wrap())
        }
        thread = thread
            .child(
                small(format!(
                    "Working on {}…",
                    job.path.file_name().unwrap_or_default().to_string_lossy()
                ))
                .color(amber())
                .w_full()
                .wrap(),
            )
            .child(button("stop", "Cancel request").on_press(|s: &mut Studio| s.cancel()))
    }
    side.child(thread)
        .child(
            row()
                .w_full()
                .center_y()
                .child(file_tag(&doc.path))
                .child(title(short(&doc.name(), 25)).grow(1.))
                .child(small(format!("{} B", doc.code.text.len()))),
        )
        .child(
            text_input(&doc.draft, type_::BODY)
                .key("prompt")
                .label("Ask Codex")
                .placeholder(
                    if s.propose {
                        "Describe one change…"
                    } else {
                        "Ask about this file…"
                    },
                    muted(),
                )
                .color(fg())
                .h(106.)
                .padding(12.)
                .radius(8.)
                .fill(bg())
                .w_full()
                .on_edit(|s: &mut Studio| &mut s.tabs[s.active].draft)
                .on_submit(|s: &mut Studio, _: &mut Tx| s.ask()),
        )
        .child(
            small("Sends this file and unsaved edits to your configured provider.")
                .w_full()
                .wrap(),
        )
        .child(
            row()
                .center_y()
                .w_full()
                .child(small("Ctrl+L   Focus").grow(1.))
                .child(
                    primary(
                        "send",
                        if s.propose {
                            "Propose edit"
                        } else {
                            "Ask Codex"
                        },
                    )
                    .disabled(s.job.is_some() || doc.draft.text.trim().is_empty())
                    .on_press(Studio::ask),
                ),
        )
}
fn confirm(s: &Studio, action: &Action) -> El {
    let single = matches!(action, Action::Close | Action::Reload);
    let message = if single {
        format!("Unsaved changes in {}", s.current().unwrap().name())
    } else {
        format!("{} unsaved files", s.dirty())
    };
    let mut buttons = row()
        .center_y()
        .gap(8.)
        .child(button("cancel", "Keep editing").on_press(|s: &mut Studio| s.pending = None));
    let discard = if matches!(action, Action::Reload) {
        "Discard and reload"
    } else if s.dirty() == 0 {
        "Stop and continue"
    } else {
        "Discard changes"
    };
    buttons = buttons.child(
        button("discard", discard).on_press(|s: &mut Studio, tx: &mut Tx| s.resolve(false, tx)),
    );
    if !matches!(action, Action::Reload) && s.dirty() != 0 {
        buttons = buttons.child(
            primary(
                "save-confirm",
                if single {
                    "Save and close"
                } else {
                    "Save all and continue"
                },
            )
            .on_press(|s: &mut Studio, tx: &mut Tx| s.resolve(true, tx)),
        )
    }
    col().w_full().h_full().fill(bg()).center().child(
        col()
            .w(520.)
            .fill(panel())
            .padding(26.)
            .radius(12.)
            .gap(18.)
            .child(
                text(message)
                    .font(TextStyle::new(20., 600.))
                    .color(fg())
                    .w_full()
                    .wrap(),
            )
            .child(
                small(if single {
                    "Discarding removes this tab’s unsaved changes."
                } else {
                    "Only saved edits will be restored. Any running request will be stopped."
                })
                .wrap()
                .w_full(),
            )
            .child(buttons),
    )
}
pub fn view(s: &Studio, _: &mut Cx<Studio>) -> El {
    if let Some(action) = &s.pending {
        return confirm(s, action);
    }
    let mut body = row().grow(1.).w_full().gap(1.);
    if s.explorer {
        body = body.child(explorer(s))
    }
    body = body.child(center(s));
    if s.assistant {
        body = body.child(assistant(s))
    }
    let mut footer = row()
        .w_full()
        .h(30.)
        .center_y()
        .px(16.)
        .gap(16.)
        .fill(panel())
        .child(
            small(format!(
                "{} open   /   {} modified",
                s.tabs.len(),
                s.dirty()
            ))
            .color(if s.dirty() > 0 { amber() } else { muted() }),
        )
        .child(
            small(short(&s.status, 65))
                .help(s.status.clone())
                .grow(1.)
                .color(fg()),
        );
    if let Some(d) = s.current() {
        let at = d.code.range().1;
        let col_num = d.code.text[..at]
            .rsplit('\n')
            .next()
            .unwrap_or_default()
            .chars()
            .count()
            + 1;
        footer = footer
            .child(small(format!(
                "Ln {}, Col {}",
                d.code.line_of_byte(at) + 1,
                col_num
            )))
            .child(small(syntax::language(&d.path)).color(mint()))
            .child(small("UTF-8"))
    }
    col()
        .w_full()
        .h_full()
        .fill(raised())
        .gap(1.)
        .child(header(s))
        .child(body)
        .child(footer)
}
