<p align="center"><img src="docs/mark.svg" width="72" alt=""></p>

<h1 align="center">Seresht</h1>
<p align="center"><strong>A native agentic IDE for Windows, built with Rust and Rune.</strong></p>
<p align="center">
  <a href="https://github.com/seresht-labs/seresht-ide/actions/workflows/ci.yml"><img alt="Windows CI" src="https://github.com/seresht-labs/seresht-ide/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://seresht-labs.github.io/seresht-ide/">Website</a> ·
  <a href="https://github.com/seresht-labs/seresht-ide/releases">Windows previews</a> ·
  <a href="https://github.com/seresht-labs/seresht-ide/issues">Report a bug</a>
</p>

Open a project, change a function and ask what the change breaks. Seresht puts a file explorer, a single editable buffer and a read-only Codex conversation side by side. The editor works without an AI account. You decide when to send a question and when to save.

> **Early preview.** Use a disposable checkout. Save before closing the window. There is no exit confirmation, recovery journal, debugger, language server or automatic patch application yet.

## Try it on Windows x64

1. Open [Releases](https://github.com/seresht-labs/seresht-ide/releases) and download `Seresht-Windows-x64.zip` from the newest successful preview. Each release includes a workspace screenshot and the dependency lockfile used for that build.
2. Extract the ZIP. Open `Seresht.exe` to explore its current directory, or drop a project folder onto the executable. Rust and Cargo are only required for source builds.
3. Try the bundled `example/main.rs` or choose a UTF-8 file up to 512 KiB. Change a line. Click **Save** or press **Ctrl+Enter** in the editor. Reopen the file to check the result.

The builds are unsigned. Compare the output of `Get-FileHash .\Seresht.exe -Algorithm SHA256` with the published `SHA256SUMS` before running. Follow your system's security policy.

## Ask about a change

Install and sign in to [Codex CLI](https://github.com/openai/codex) separately. Make sure `codex.exe` is available on PATH, then restart Seresht. Try changing a boundary check and asking **Which inputs would behave differently now?** Press Enter in the question field to submit or Shift+Enter to insert a line break.

Each request starts a fresh `codex exec` process in the selected workspace with `--ephemeral --sandbox read-only`. The prompt includes the active file path and **the complete buffer, including unsaved edits**. Your configured provider may process that content and charge for usage. Read-only mode restricts writes. It does not prevent Codex from reading other accessible files or using configured integrations. Only open trusted projects and keep secrets out of requests.

## Build from source

Use stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, a Windows SDK and Git. The first build downloads dependencies from GitHub and crates.io. [Rune](https://github.com/anomalyco/rune) is pinned to a specific pre-release revision in `Cargo.toml`.

```powershell
git clone https://github.com/seresht-labs/seresht-ide.git
cd seresht-ide
cargo run
```

You can also double-click `Seresht.cmd` from a source checkout. To start in a different folder, run `cargo run -- "D:\projects\example"` or set `SERESHT_ROOT` before launch.

## Verify a build

```powershell
cargo fmt --check
cargo test --locked
cargo run -- --snap target/workspace.png
```

The Windows workflow checks formatting, runs Rust tests, builds the executable and renders the Rune workspace headlessly. It also checks that the Windows executable opens a responsive window. Successful builds of application changes on `main` publish a prerelease. Pull requests run checks without release permissions.

| Manual check | Expected behavior |
| --- | --- |
| Edit a file, then choose another | The original buffer stays open until you save or discard the edits. |
| Change the same file externally, then save | Seresht reports a conflict. Copy your edits before reloading. |
| Type `سرشت با Rust ساخته می‌شود.` in both fields | Check shaping, cursor movement, selection and pasted text. Report any mismatch with a screenshot. |
| Ask Codex about an unsaved line | The response should reflect the edit. The file on disk should stay unchanged. |

For a file-only check without Rune or network access, run `rustc --edition 2024 --test src/work.rs -o work-tests.exe` and then `.\work-tests.exe`.

## Project map

- [src/main.rs](src/main.rs) owns the Rune view, buffer state and background response handling.
- [src/work.rs](src/work.rs) handles file validation, conflict checks, replacement writes and Codex process I/O.
- [docs/](docs/) contains the static site and its local example. GitHub Pages serves this directory from `main`.

When [filing an issue](https://github.com/seresht-labs/seresht-ide/issues/new), include the preview tag, Windows version, reproduction steps and expected result. Remove private paths, code and credentials from logs and screenshots.
