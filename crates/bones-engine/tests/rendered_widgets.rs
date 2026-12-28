//! Widgets drawn by the real renderer in an offscreen window. One test in a
//! process of its own, because SDL runs one window per process.

#![cfg(feature = "test-render")]

use std::path::PathBuf;

use bones_engine::messages::ui::kinds::Label;
use bones_engine::messages::ui::{Root, Spec, WidgetProps};
use bones_engine::test::App;
use bones_engine::Kernel;

const SIZE: (u32, u32) = (400, 200);

#[test]
fn text_is_letters_on_the_background_and_not_blocks() {
    let extension = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/extensions/hello-demo/target/wasm32-wasip2/release/hello_demo.wasm");
    let kernel = Kernel::new()
        .window("bones-test", SIZE.0, SIZE.1)
        .offscreen()
        .ui();
    let mut app = App::with_kernel(kernel, extension).unwrap();
    let text = Label {
        text: "OOOOOOOOOO".into(),
    };
    app.send(&Spec {
        root: Root::Screen,
        body: text.node(0),
    })
    .step(1);

    let shot = app.screenshot().unwrap();
    let background = shot.pixel(SIZE.0 - 20, SIZE.1 - 20).unwrap();
    // How far each pixel is from the background, without the window's edge.
    let ink: Vec<(u32, u32, u32)> = (4..SIZE.1 - 4)
        .flat_map(|y| (4..SIZE.0 - 4).map(move |x| (x, y)))
        .map(|(x, y)| {
            let green = shot.pixel(x, y).unwrap()[1];
            (x, y, green.abs_diff(background[1]) as u32)
        })
        .filter(|(_, _, ink)| *ink > 0)
        .collect();
    assert!(!ink.is_empty(), "nothing was drawn");
    let span = |of: fn(&(u32, u32, u32)) -> u32| {
        ink.iter().map(of).max().unwrap() - ink.iter().map(of).min().unwrap() + 1
    };
    let area = span(|at| at.0) * span(|at| at.1);
    let darkest = ink.iter().map(|at| at.2).max().unwrap();
    let total: u32 = ink.iter().map(|at| at.2).sum();
    // Letters leave most of their line free; blocks fill it.
    let filled = total * 100 / (area * darkest);
    assert!(filled < 50, "{filled} % of the text's box is filled");
}
