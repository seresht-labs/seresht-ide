# Seresht · Agentic IDE

Native Rust desktop prototype using [Rune](https://github.com/anomalyco/rune/commit/4c08c14680b4a72d0a2fb9907726ebc6b3ef0583).

## Windows

Install Rust stable MSVC and Visual Studio C++ Build Tools. The first build needs GitHub and crates.io. Double-click Seresht.cmd to explore this project, or drop a trusted project folder onto it. The launcher uses Cargo. The interface is a native window.

Open a UTF-8 file up to 512 KiB. Save with the button or Ctrl+Enter in the editor. Save or discard before switching files. Copy pending edits before closing the window, which has no exit confirmation yet. Refresh updates the listing. Select the file again to reload from disk.

## Codex

Install and sign in to Codex CLI separately. Press Enter in the question field or click Ask Codex to send your question, the full active buffer and its path to the configured provider. Shift+Enter adds a line. Each request starts a new ephemeral read-only session in the launch directory. Codex may access other readable files according to its configuration. Use trusted projects only and keep secrets out of requests. Responses are advisory. There is no automatic patching, cancellation or session history.

## Verification

Run cargo test and cargo run -- --snap target/preview.png with network access for the initial dependency fetch. To test file operations offline in PowerShell, run the following from the project directory.

    rustc --edition 2024 --test src/work.rs -o "$env:TEMP/seresht-tests.exe"
    & "$env:TEMP/seresht-tests.exe"

Check mixed-script entry, selection, cursor movement and copy/paste manually in both fields.

    سرشت با Rust ساخته می‌شود.
