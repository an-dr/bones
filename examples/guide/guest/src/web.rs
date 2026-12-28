//! Snippets of Docs: Web panels

const PAGE: &str = "<h1>Hello</h1>";

fn open() {
    use bones_engine_messages::guest::bus;

    // guide: open
    use bones_engine_messages::guest::bindings::bones::extension::host_api::subscribe;
    use bones_engine_messages::web::{Command, OpenPanel, PanelSource};

    subscribe("web/*"); // every web/* event, a prefix pattern
    let opened = bus::web(&Command::Open(OpenPanel {
        panel: "main",
        source: PanelSource::Html(PAGE),
    }));
    if opened.is_err() {
        // the application was composed without web panels
    }
    // guide: end
}
