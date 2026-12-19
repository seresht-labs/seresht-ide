//! Workspace-local navigation metadata. No document text, agent prompts or answers.
use crate::work;
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io,
    path::{Component, Path, PathBuf},
};

pub const MAX_TABS: usize = 24;
pub struct Session {
    pub tabs: Vec<(PathBuf, usize)>,
    pub active: usize,
}

pub fn location(root: &Path) -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_STATE_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    Some(
        base.join("Seresht/sessions")
            .join(format!("{:016x}.tabs", hash.finish())),
    )
}

pub fn write(path: &Path, root: &Path, session: &Session) -> io::Result<()> {
    let mut data = format!("{}\n", session.active);
    for (p, offset) in &session.tabs {
        if let Some(name) = p.strip_prefix(root).ok().and_then(Path::to_str)
            && !name.contains(['\n', '\r', '\t'])
        {
            data.push_str(&format!("{offset}\t{name}\n"));
        }
    }
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, data)?;
    fs::rename(temp, path)
}

pub fn load(path: &Path, root: &Path) -> Option<Session> {
    if path.metadata().ok()?.len() > 128 * 1024 {
        return None;
    }
    let data = fs::read_to_string(path).ok()?;
    let mut lines = data.lines();
    let active = lines.next()?.parse().ok()?;
    let tabs = lines
        .take(MAX_TABS)
        .filter_map(|line| {
            let (offset, name) = line.split_once('\t')?;
            let mut current = root.to_owned();
            for part in Path::new(name).components() {
                let Component::Normal(segment) = part else {
                    return None;
                };
                if !work::visible(&segment.to_string_lossy()) {
                    return None;
                }
                current.push(segment);
                if current.symlink_metadata().ok()?.is_symlink() {
                    return None;
                }
            }
            if !current.is_file()
                || !current
                    .canonicalize()
                    .ok()?
                    .starts_with(root.canonicalize().ok()?)
            {
                return None;
            }
            Some((current, offset.parse().ok()?))
        })
        .collect();
    Some(Session { tabs, active })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_is_relative_and_rejects_traversal() {
        let root = std::env::temp_dir().join(format!("seresht-session-{}", std::process::id()));
        fs::create_dir_all(root.join("src")).unwrap();
        let p = root.join("src/سلام.rs");
        fs::write(&p, "PRIVATE CONTENT").unwrap();
        let cache = root.join("cache");
        write(
            &cache,
            &root,
            &Session {
                active: 0,
                tabs: vec![(p.clone(), 6)],
            },
        )
        .unwrap();
        assert!(!fs::read_to_string(&cache).unwrap().contains("PRIVATE"));
        assert_eq!(load(&cache, &root).unwrap().tabs, [(p, 6)]);
        fs::write(&cache, "0\n4\t../secret\n1\t.env\n").unwrap();
        assert!(load(&cache, &root).unwrap().tabs.is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
