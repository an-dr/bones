//! Runs the built extension headless and checks that it hears the page.

use bones_engine::messages::web::PageMessage;
use bones_engine::test::App;
use bones_engine::wasm::Permissions;

fn app() -> App {
    let wasm =
        bones_engine::test::build(concat!(env!("CARGO_MANIFEST_DIR"), "/../extension")).unwrap();
    // The same permissions as in app/src/app.rs.
    let permissions = Permissions::none().subscribe(["web/page-message"]);
    App::load(wasm, permissions).unwrap()
}

#[test]
fn it_logs_what_the_page_sends() {
    let mut app = app();
    app.send(&PageMessage {
        owner: "page",
        panel: "main",
        json: r#"{"click":true}"#,
    })
    .step(1);

    let logs = app.logs();
    assert!(
        logs.iter()
            .any(|line| line.contains("message 1 from the page")),
        "{logs:?}"
    );
}

#[test]
fn it_keeps_running_without_warnings() {
    let mut app = app();
    app.step(120);
    assert!(app.is_running(), "quarantined: {:?}", app.logs());
    let problems: Vec<String> = app
        .logs()
        .into_iter()
        .filter(|line| line.starts_with("WARN") || line.starts_with("ERROR"))
        .collect();
    assert!(problems.is_empty(), "{problems:?}");
}
