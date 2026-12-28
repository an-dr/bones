//! Snippets of Docs: Programs and folders

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

fn start(project: PathBuf) -> Result<(), String> {
    // guide: launch
    use bones_engine::launch::{launch, Launched, Program};

    let editor = Program {
        program: "code".into(),
        args: vec![".".into()],
        cwd: project,
        env: Vec::new(),
    };
    match launch(&editor)? {
        Launched::Started => {}
        Launched::NotFound { searched } => {
            println!("{searched} is not installed; choose another editor");
        }
    }
    // guide: end
    Ok(())
}

fn terminal(project: &Path) -> Result<(), String> {
    // guide: terminal
    bones_engine::launch::open_terminal(project, Some("git status"))?;
    // guide: end
    Ok(())
}

fn watch(pictures: &Path, sender: Sender<Vec<PathBuf>>) -> Result<(), String> {
    // guide: watch
    use bones_engine::watch::{Watcher, DEFAULT_QUIET};

    // The closure runs on the watcher's own thread, so it only hands over.
    let mut watcher = Watcher::new(DEFAULT_QUIET, move |_id, change| {
        let _ = sender.send(change.paths);
    })?;
    let id = watcher.watch(pictures, true)?; // true: subfolders too

    // later
    watcher.unwatch(id);
    // guide: end
    Ok(())
}
