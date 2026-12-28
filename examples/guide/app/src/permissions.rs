//! Snippets of Docs: Permissions

use std::path::Path;

use bones_engine::consent::{Consent, Manifest, PromptAnswer, Status};
use bones_engine::lua::{LuaControl, Permissions};
use bones_engine::messages::ui::Node;
use bones_engine::ui::Event;

fn capabilities(data: &Path) -> Consent {
    // guide: capabilities
    use bones_engine::consent::{Capability, Consent};

    let consent = Consent::open(
        data.join("consent.json"),
        vec![
            Capability::new("desktop", "use the clipboard, files, and web", &["os/*"]),
            Capability::new("updates", "install updates", &["deployment/*"]),
        ],
    );
    // guide: end
    consent
}

fn start(consent: &Consent, control: &LuaControl, guests: &Path) -> Result<Option<Node>, String> {
    // guide: start
    let manifest = Manifest::read(&guests.join("tiler"))?;
    let denied = consent.deny_list("tiler", &manifest);
    control.set_permissions("tiler", Permissions::deny(denied));

    // Some(prompt) while the user has not answered: place it in your widget tree.
    let prompt = match consent.status("tiler", &manifest) {
        Status::Pending => Some(consent.prompt("tiler", &manifest, 100)),
        Status::Answered { .. } => None,
    };
    // guide: end
    Ok(prompt)
}

fn answer(
    consent: &mut Consent,
    control: &LuaControl,
    manifest: &Manifest,
    event: &Event,
) -> Result<(), String> {
    // guide: answer
    if let Some(answer) = PromptAnswer::from_event(100, event) {
        let granted = match answer {
            PromptAnswer::Allow => manifest.requests.clone(),
            PromptAnswer::Refuse => Vec::new(),
        };
        consent.answer("tiler", manifest, &granted)?;
        let denied = consent.deny_list("tiler", manifest);
        control.set_permissions("tiler", Permissions::deny(denied));
    }
    // guide: end
    Ok(())
}
