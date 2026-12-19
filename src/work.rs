use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub fn visible(name: &str) -> bool {
    !matches!(
        name,
        ".git" | "target" | "node_modules" | ".venv" | "dist" | ".next" | "__pycache__"
    ) && !name.starts_with(".env")
        && !name.starts_with(".seresht-")
}

pub fn create(dir: &Path, name: &str) -> io::Result<PathBuf> {
    if name.trim().is_empty()
        || name.trim() != name
        || name.ends_with('.')
        || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || !visible(name)
        || name.chars().any(char::is_control)
    {
        return Err(io::Error::other(
            "Enter one visible file name without a path",
        ));
    }
    let path = dir.join(name);
    fs::File::create_new(&path)?;
    Ok(path)
}

pub fn entries(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = vec![];
    for item in fs::read_dir(dir)? {
        let item = item?;
        let kind = item.file_type()?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if item.metadata()?.file_attributes() & 0x400 != 0 {
                continue;
            }
        }
        let name = item.file_name();
        let label = name.to_string_lossy();
        if (!kind.is_dir() && !kind.is_file()) || !visible(&label) {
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
            "Disk changed. Copy your edits or use Reload.",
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

pub fn index(root: PathBuf) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![root];
    let mut budget = 25_000;
    while let Some(dir) = dirs.pop() {
        let Ok(items) = entries(&dir) else { continue };
        for item in items {
            if budget == 0 {
                return files;
            }
            budget -= 1;
            if item.is_dir() {
                dirs.push(item)
            } else {
                files.push(item)
            }
        }
    }
    files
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
    fn create_never_overwrites_or_escapes() {
        let root = std::env::temp_dir().join(format!("seresht-create-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let file = create(&root, "درس.rs").unwrap();
        fs::write(&file, "kept").unwrap();
        for invalid in [
            "درس.rs",
            "../escape",
            "a/b",
            "a\\b",
            "x:stream",
            ".env.local",
            "..",
            " ",
        ] {
            assert!(create(&root, invalid).is_err());
        }
        assert_eq!(read(&file).unwrap(), "kept");
        fs::remove_dir_all(&root).unwrap();
    }
    #[test]
    fn reject_binary() {
        let path = std::env::temp_dir().join(format!("binary-{}", std::process::id()));
        fs::write(&path, b"a\0b").unwrap();
        assert!(read(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
