//! Snippets of Docs: Web panels

const PAGE: &str = "<h1>Hello</h1>";

fn open() -> Result<(), bones_engine_messages::guest::bus::SendError> {
    use bones_engine_messages::guest::bus;

    // guide: open
    use bones_engine_messages::guest::bindings::bones::extension::host_api::subscribe;
    use bones_engine_messages::web::{Command, OpenPanel, PanelSource};

    subscribe("web/*"); // every web/* event, a prefix pattern
    bus::web(&Command::Open(OpenPanel {
        panel: "main",
        source: PanelSource::Html(PAGE),
    }))?;
    // guide: end
    Ok(())
}
