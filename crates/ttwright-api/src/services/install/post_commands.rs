// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use super::ManifestLoader;
use crate::services::find_file_case_insensitive;
use crate::services::runtime::Containment;
use anyhow::{Context, Result};
use std::path::{Component, Path, PathBuf};
use ttwright_contract::REDIRECT_DIR;
use ttwright_core::models::{PostCommand, TtwManifest};

/// What the location of a post-installation target is called in the result.
pub(crate) const POST_INSTALL_LOCATION: &str = "(post-installation step)";

/// A file a post-installation step works on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PostPath {
    /// The file to work on; always inside the destination.
    pub path: PathBuf,
    /// Set when the manifest named a place outside the destination: that place. `path` is the redirect.
    pub meant: Option<PathBuf>,
}

/// One post-installation command, parsed.
enum Command {
    Delete(PostPath),
    Rename { old: PostPath, new_name: String },
}

impl ManifestLoader {
    /// Get post-installation commands from manifest
    pub fn get_post_commands(manifest: &TtwManifest) -> Vec<PostCommand> {
        manifest.post_commands.clone().unwrap_or_default()
    }

    /// The places the commands name that are outside `destination`, with where each one goes instead
    /// (`_ttwright_game_root/` in the destination). Nothing is touched. A command that does not parse is skipped:
    /// the run reports it when it executes.
    pub fn redirected_post_targets(
        post_commands: &[PostCommand],
        destination: &str,
    ) -> Vec<ttwright_contract::RedirectedFile> {
        post_commands
            .iter()
            .filter_map(|c| c.value.as_deref())
            .filter_map(|value| parse_command(value, destination).ok())
            .map(|command| match command {
                Command::Delete(p) | Command::Rename { old: p, .. } => p,
            })
            .filter_map(|p| redirect_record(&p, destination))
            .collect()
    }

    /// Execute post-installation commands (translated from Windows to Linux)
    /// These are typically rename/delete operations for BSA files.
    pub fn execute_post_commands(
        post_commands: &[PostCommand],
        destination: &str,
    ) -> Result<(usize, usize)> {
        let mut success = 0;
        let mut failed = 0;

        for cmd in post_commands {
            let value = match &cmd.value {
                Some(v) => v,
                None => continue,
            };

            match Self::execute_single_command(value, destination) {
                Ok(_) => success += 1,
                Err(e) => {
                    tracing::warn!("  PostCommand failed: {} - {}", value, e);
                    failed += 1;
                }
            }
        }

        Ok((success, failed))
    }

    /// Execute a single Windows command translated to Linux.
    fn execute_single_command(cmd: &str, destination: &str) -> Result<()> {
        let guard = Containment::new(Path::new(destination));
        match parse_command(cmd, destination)? {
            Command::Delete(target) => {
                let path = target.path;
                // The last line of defence, on the final path (links and `..` resolved).
                guard.check(&path)?;
                if let Some(path) = on_disk(&path, &guard)? {
                    std::fs::remove_file(&path)
                        .with_context(|| format!("Failed to delete: {}", path.display()))?;
                    tracing::info!("  Deleted: {}", path.display());
                }
            }
            Command::Rename { old, new_name } => {
                let old_path = old.path;
                guard.check(&old_path)?;

                if let Some(old_path) = on_disk(&old_path, &guard)? {
                    let new_path = old_path.with_file_name(&new_name);
                    guard.check(&new_path)?;
                    std::fs::rename(&old_path, &new_path).with_context(|| {
                        format!(
                            "Failed to rename: {} -> {}",
                            old_path.display(),
                            new_path.display()
                        )
                    })?;
                    tracing::info!(
                        "  Renamed: {} -> {}",
                        old_path.file_name().unwrap_or_default().to_string_lossy(),
                        new_name
                    );
                } else {
                    tracing::info!("  Skip rename (not found): {}", old_path.display());
                }
            }
        }

        Ok(())
    }
}

/// The file that `path` names, or `None` when there is none. A command is written for Windows, where the case of a
/// name does not matter, so a file whose name differs in case only is that file.
fn on_disk(path: &Path, guard: &Containment) -> Result<Option<PathBuf>> {
    let found = find_file_case_insensitive(path);
    if let Some(found) = &found {
        guard.check(found)?;
    }
    Ok(found)
}

fn parse_command(cmd: &str, destination: &str) -> Result<Command> {
    let cmd = cmd.trim();
    let cmd = in_destination(strip_shell_prefix(cmd), destination);

    if cmd.get(..4).is_some_and(|v| v.eq_ignore_ascii_case("del ")) {
        let path = cmd[4..].trim().trim_matches('"');
        Ok(Command::Delete(post_command_path(destination, path)?))
    } else if cmd.get(..4).is_some_and(|v| v.eq_ignore_ascii_case("ren ")) {
        let parts: Vec<&str> = cmd[4..]
            .trim()
            .split('"')
            .filter(|s| !s.trim().is_empty())
            .collect();

        if parts.len() >= 2 {
            let old = post_command_path(destination, parts[0].trim())?;
            let new_name = parts[1].trim();
            if !is_plain_filename(new_name) {
                anyhow::bail!("Refusing rename target that is not a plain filename: {new_name}");
            }
            Ok(Command::Rename {
                old,
                new_name: new_name.to_owned(),
            })
        } else {
            anyhow::bail!("ren needs a source and a new name: {cmd}");
        }
    } else {
        // The feature check refuses other commands before the install starts; never skip one silently.
        anyhow::bail!("Unsupported post-install command: {cmd}");
    }
}

/// The `text` of a manifest with the separators of this system, and with the destination in it as it is. Windows reads
/// no `/` in a destination that starts with `\\?\`, so nothing in it may be changed.
pub(crate) fn in_destination(text: &str, destination: &str) -> String {
    text.replace(['\\', '/'], std::path::MAIN_SEPARATOR_STR)
        .replace("%DESTINATION%", destination)
}

/// The result's record of a target the manifest meant outside the destination.
pub(crate) fn redirect_record(
    target: &PostPath,
    destination: &str,
) -> Option<ttwright_contract::RedirectedFile> {
    let meant = target.meant.as_ref()?;
    Some(crate::services::redirected_file(
        ttwright_contract::RedirectedStep::PostInstall,
        POST_INSTALL_LOCATION.to_owned(),
        meant,
        &target.path,
        Path::new(destination),
    ))
}

/// The command after a leading `cmd.exe /C` or `cmd /C`, in any case.
fn strip_shell_prefix(cmd: &str) -> &str {
    let mut rest = cmd;
    for prefix in ["cmd.exe /c ", "cmd /c "] {
        if rest
            .get(..prefix.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(prefix))
        {
            rest = rest[prefix.len()..].trim_start();
        }
    }
    rest
}

/// The file a post-installation step works on. A path outside `destination` (an absolute path, or `..` out of it)
/// is redirected below `<destination>/_ttwright_game_root/`, keeping its folders; ttwright never works on a file
/// outside the destination.
pub(crate) fn post_command_path(destination: &str, raw_path: &str) -> Result<PostPath> {
    let destination_path = normalize_lexical(PathBuf::from(destination))?;
    let raw = PathBuf::from(raw_path);
    let joined = if raw.is_absolute() {
        raw.clone()
    } else {
        destination_path.join(&raw)
    };
    if let Ok(path) = normalize_lexical(joined.clone())
        && path.starts_with(&destination_path)
    {
        return Ok(PostPath { path, meant: None });
    }
    // Outside: keep the named folders (the plain names; no root, no `..`) under the redirect folder.
    let meant = normalize_lexical(joined.clone()).unwrap_or(joined);
    let kept: PathBuf = meant
        .components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    if kept.as_os_str().is_empty() {
        anyhow::bail!("Refusing post-install path with no file name: {raw_path}");
    }
    Ok(PostPath {
        path: destination_path.join(REDIRECT_DIR).join(kept),
        meant: Some(meant),
    })
}

fn is_plain_filename(name: &str) -> bool {
    let path = PathBuf::from(name);
    let mut components = path.components();
    matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none()
}

fn normalize_lexical(path: PathBuf) -> Result<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir => {
                if !normalized.pop() {
                    anyhow::bail!("Refusing path traversal in post-install command");
                }
            }
        }
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::ManifestLoader;
    use std::fs;
    use std::path::PathBuf;
    use ttwright_core::models::PostCommand;
    use ttwright_testkit::{covers, ids};

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ttw_installer_{name}_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn post_commands_delete_inside_destination() {
        covers(&[ids::install::features::POST_COMMAND_DEL]);
        let dir = test_dir("delete_inside");
        let file = dir.join("delete-me.txt");
        fs::write(&file, b"remove").unwrap();

        let commands = [PostCommand {
            value: Some(format!("cmd.exe /C del \"{}\"", file.display())),
            wait: false,
            hidden: false,
            extra: Default::default(),
        }];

        let (success, failed) =
            ManifestLoader::execute_post_commands(&commands, &dir.to_string_lossy()).unwrap();

        assert_eq!((success, failed), (1, 0));
        assert!(!file.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn post_commands_redirect_delete_outside_destination() {
        let dir = test_dir("delete_outside");
        let outside = std::env::temp_dir().join(format!(
            "ttw_installer_outside_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&outside, b"keep").unwrap();

        let commands = [PostCommand {
            value: Some(format!("cmd.exe /C del \"{}\"", outside.display())),
            wait: false,
            hidden: false,
            extra: Default::default(),
        }];

        let (success, failed) =
            ManifestLoader::execute_post_commands(&commands, &dir.to_string_lossy()).unwrap();

        // The step is redirected into the destination (the file there does not exist: nothing to delete); the file
        // outside is never touched.
        assert_eq!((success, failed), (1, 0));
        assert!(outside.exists());
        fs::remove_file(outside).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn post_commands_reject_rename_to_relative_path() {
        let dir = test_dir("rename_relative_path");
        let file = dir.join("old.txt");
        fs::write(&file, b"keep").unwrap();

        let commands = [PostCommand {
            value: Some(format!(
                "cmd.exe /C ren \"{}\" \"../outside.txt\"",
                file.display()
            )),
            wait: false,
            hidden: false,
            extra: Default::default(),
        }];

        let (success, failed) =
            ManifestLoader::execute_post_commands(&commands, &dir.to_string_lossy()).unwrap();

        assert_eq!((success, failed), (0, 1));
        assert!(file.exists());
        assert!(!dir.join("..").join("outside.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn post_commands_reject_rename_to_current_dir() {
        let dir = test_dir("rename_current_dir");
        let file = dir.join("old.txt");
        fs::write(&file, b"keep").unwrap();

        let commands = [PostCommand {
            value: Some(format!("cmd.exe /C ren \"{}\" \".\"", file.display())),
            wait: false,
            hidden: false,
            extra: Default::default(),
        }];

        let (success, failed) =
            ManifestLoader::execute_post_commands(&commands, &dir.to_string_lossy()).unwrap();

        assert_eq!((success, failed), (0, 1));
        assert!(file.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    /// On Windows the canonical path starts with `\\?\`, and `/` is no separator in it.
    #[test]
    fn a_command_reaches_its_file_when_the_destination_is_a_canonical_path() {
        let dir = ttwright_testkit::TempDir::new("canonical");
        for name in ["old.txt", "delete-me.txt"] {
            fs::write(dir.join(name), b"made up").unwrap();
        }
        let commands = [
            r#"cmd.exe /C ren "%DESTINATION%\old.txt" "new.txt""#,
            r#"cmd.exe /C del "%DESTINATION%/delete-me.txt""#,
        ];
        let commands = commands.map(|command| PostCommand {
            value: Some(command.to_owned()),
            wait: false,
            hidden: false,
            extra: serde_json::Map::new(),
        });
        let destination = dir.path().canonicalize().unwrap();
        let ran = ManifestLoader::execute_post_commands(&commands, &destination.to_string_lossy())
            .unwrap();
        assert_eq!(ran, (2, 0));
        assert!(dir.join("new.txt").is_file() && !dir.join("old.txt").exists());
        assert!(!dir.join("delete-me.txt").exists());
    }

    /// Run one command in `dir` and say how it ended: (done, failed).
    fn run(dir: &ttwright_testkit::TempDir, command: &str) -> (usize, usize) {
        let commands = [PostCommand {
            value: Some(command.to_owned()),
            wait: false,
            hidden: false,
            extra: serde_json::Map::new(),
        }];
        ManifestLoader::execute_post_commands(&commands, &dir.path().display().to_string()).unwrap()
    }

    #[test]
    fn a_command_finds_its_file_whatever_the_case_of_its_name() {
        let dir = ttwright_testkit::TempDir::new("post-case");
        ttwright_testkit::write(&dir.join("Sub/Old.BSA"), b"synthetic");
        ttwright_testkit::write(&dir.join("Sub/Gone.txt"), b"synthetic");
        let rename = r#"CMD /C REN "%DESTINATION%\sub\old.bsa" "New.bsa""#;
        assert_eq!(run(&dir, rename), (1, 0));
        assert!(!dir.join("Sub/Old.BSA").exists() && dir.join("Sub/New.bsa").is_file());
        assert_eq!(
            run(&dir, r#"cmd.exe /c DEL "%DESTINATION%\sub\gone.TXT""#),
            (1, 0)
        );
        assert!(!dir.join("Sub/Gone.txt").exists());
        // A resumed install runs the commands again: a file that is gone already is no failure.
        assert_eq!(run(&dir, rename), (1, 0));
        assert!(dir.join("Sub/New.bsa").is_file());
    }

    #[test]
    fn a_command_that_cannot_be_done_is_counted_as_failed() {
        let dir = ttwright_testkit::TempDir::new("post-bad");
        ttwright_testkit::write(&dir.join("folder/inside.txt"), b"synthetic");
        for command in [
            "copy a b",
            r#"ren "%DESTINATION%\only-one-name""#,
            // `del` works on files. It must not take a folder with it.
            r#"del "%DESTINATION%\folder""#,
        ] {
            assert_eq!(run(&dir, command), (0, 1), "{command}");
        }
        assert!(dir.join("folder/inside.txt").is_file());
    }
}
