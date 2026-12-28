//! Snippets of Docs: AI support

use std::path::{Path, PathBuf};

use bones_engine::Kernel;

fn main(install_dir: PathBuf, opened: PathBuf) -> bones_engine::Result<()> {
    // guide: compose
    use bones_engine::ai::{AiModule, Setup};

    let module = AiModule::new(Setup::new().plugin(install_dir.join("plugins/my-app")));
    let workspace = module.workspace(); // keep this handle
    let kernel = Kernel::new().window("App", 900, 600).module(module);

    // whenever the user opens a folder
    workspace.set(Some(opened));
    // guide: end
    kernel.run()?;
    Ok(())
}

fn announce(root: &Path) -> Result<(), bones_engine::ai::Error> {
    // guide: section
    use bones_engine::ai::{remove_section, set_section, Lifetime, Section};

    let section = Section {
        id: "my-app-review".into(),
        lifetime: Lifetime::Temporary,
        text: "A review is open in My App. Read `.my-app/review.md` first.".into(),
    };
    set_section(&root.join("AGENTS.md"), &section)?;

    // when the review is closed
    remove_section(&root.join("AGENTS.md"), "my-app-review")?;
    // guide: end
    Ok(())
}
