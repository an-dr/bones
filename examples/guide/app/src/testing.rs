//! Snippets of Docs: Testing an extension: a test of the drawing page's
//! extension, in examples/guide/extension.

// guide: test
use bones_engine::messages::gfx::DrawRect;
use bones_engine::messages::input::KeyDown;
use bones_engine::test::App;

#[test]
fn the_rectangle_moves_right() {
    let wasm = bones_engine::test::build("../extension").unwrap(); // cargo build for wasm32-wasip2
    let mut app = App::load(&wasm).unwrap();

    app.step(1);
    let before = app.published::<DrawRect>()[0].x;
    app.clear();

    app.send(&KeyDown { key: "Right" }).step(10);
    assert!(app.published::<DrawRect>().last().unwrap().x > before);
}
// guide: end
