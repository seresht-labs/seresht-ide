use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub fn entries(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = vec![];
    for item in fs::read_dir(dir)? {
        let item = item?;
        let kind = item.file_type()?;
        let name = item.file_name();
        let label = name.to_string_lossy();
        if (!kind.is_dir() && !kind.is_file())
            || matches!(label.as_ref(), ".git" | "target" | "node_modules" | ".venv")
            || label.starts_with(".env")
        {
            continue;
        }
        files.push(item.path());
    }
    files.sort_by_cached_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
    Ok(files)
}

pub fn read(path: &Path) -> io::Result<String> {
    if !path.is_file() || path.symlink_metadata()?.is_symlink() || path.metadata()?.len() > 524288 {
        return Err(io::Error::other("Open a regular UTF-8 file up to 512 KiB"));
    }
    let body = fs::read_to_string(path)?;
    if body.contains('\0') {
        return Err(io::Error::other("Binary file"));
    }
    Ok(body)
}

pub fn save(path: &Path, base: &str, body: &str) -> io::Result<()> {
    if body.len() > 524288 || body.contains('\0') {
        return Err(io::Error::other("Can only save UTF-8 text up to 512 KiB"));
    }
    if read(path)? != base {
        return Err(io::Error::other(
            "File changed on disk. Copy your edits before reloading.",
        ));
    }
    let temp = path.with_file_name(format!(".seresht-{}.tmp", std::process::id()));
    let mut out = fs::File::create_new(&temp)?;
    let result = (|| {
        out.set_permissions(path.metadata()?.permissions())?;
        out.write_all(body.as_bytes())?;
        out.sync_all()?;
        drop(out);
        if read(path)? != base {
            return Err(io::Error::other("File changed during save"));
        }
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

pub fn ask(root: &Path, input: String) -> String {
    run(root, &input).unwrap_or_else(|e| format!("Codex failed · {e}"))
}
fn run(root: &Path, input: &str) -> io::Result<String> {
    let mut cmd = Command::new("codex");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .current_dir(root)
        .args([
            "exec",
            "--ephemeral",
            "--skip-git-repo-check",
            "--sandbox",
            "read-only",
            "--color",
            "never",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().unwrap();
    let bytes = input.as_bytes().to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&bytes));
    let output = child.wait_with_output()?;
    let sent = writer
        .join()
        .map_err(|_| io::Error::other("Input thread failed"))?;
    if !output.status.success() {
        let msg = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!(
            "{} · {}",
            output.status,
            msg.lines().last().unwrap_or("Check Codex sign-in")
        )));
    }
    sent?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_cycle() {
        let dir = std::env::temp_dir().join(format!("seresht-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("درس.rs");
        fs::write(&file, "سلام\r\n").unwrap();
        fs::write(dir.join(".env.local"), "test").unwrap();
        assert_eq!(entries(&dir).unwrap(), vec![file.clone()]);
        save(&file, "سلام\r\n", "می‌نویسم\r\n").unwrap();
        assert!(save(&file, "سلام\r\n", "overwrite").is_err());
        assert!(save(&file, "می‌نویسم\r\n", &"x".repeat(524289)).is_err());
        assert_eq!(read(&file).unwrap(), "می‌نویسم\r\n");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn reject_binary() {
        let path = std::env::temp_dir().join(format!("binary-{}", std::process::id()));
        fs::write(&path, b"a\0b").unwrap();
        assert!(read(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
