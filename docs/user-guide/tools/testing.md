# Testing an extension

This page shows how to test a built extension in an ordinary `cargo test`, without a window: load the real `.wasm`, send it input, step frames, and check what it published, down to the draw commands of each frame. When the pixels matter, take a screenshot from an offscreen window.

**API:** [`bones-engine`'s `test` feature](../../../crates/bones-engine/src/test/README.md) · **Example:** the `checks/` crate of any `bones-develop new --extension` project

## The idea

An extension never draws pixels or touches the machine: everything it does is a message. So a test that records its messages sees everything it did, and its picture is plain data that a test compares as text.

`bones-engine`'s `test` feature runs the real extension host on a headless kernel, so the extension runs exactly as in the application, with the same watchdog and budgets, and with the [permissions](../extensions/permissions.md) you give it. Give it those of the application: a missing grant then fails the test instead of the product. Frames step at a fixed 1/60 s, so every run sees the same thing.

An extension and its tests live in two crates side by side, because one crate cannot be both a `wasm32-wasip2` library and a native test:

```text
pong/
├── extension/   the cdylib built for wasm32-wasip2
└── checks/      native tests that use bones-engine's test feature
```

## Try it

<!-- generated: snippet examples/guide/app/src/testing.rs#test -->

```rust
use bones_engine::messages::gfx::DrawRect;
use bones_engine::messages::input::KeyDown;
use bones_engine::test::App;
use bones_engine::wasm::Permissions;

#[test]
fn the_rectangle_moves_right() {
    let wasm = bones_engine::test::build("../extension").unwrap(); // cargo build for wasm32-wasip2
    let permissions = Permissions::none().graphics().input(); // as in the application
    let mut app = App::load(&wasm, permissions).unwrap();

    app.step(1);
    let before = app.published::<DrawRect>()[0].x;
    app.clear();

    app.send(&KeyDown { key: "Right" }).step(10);
    assert!(app.published::<DrawRect>().last().unwrap().x > before);
}
```

<!-- /generated -->

Read it as a story: build the extension, run one frame and note where the rectangle is, forget what was recorded, press Right and run ten frames, and check that the rectangle drew further right. The extension is the one on the [drawing page](../app/drawing-and-input.md#try-it), and the repository's tests run this test against it.

## How to

### Click a widget

`app.send(&Clicked { id: 1 })` delivers a widget event as the application does: on the extension's own topic, `ui/<name>/clicked`; an `os::Reply` goes to `os/<name>/reply`. An extension that subscribed to the wrong topic fails its test.

### Check one frame's output

`published` collects everything since the last `clear()`. For a single frame: `clear()`, `step(1)`, then read.

### Catch any visual change

`frame_text()` is the last frame as text, one draw command per line, grouped by sender. Compare it with a saved snapshot: any change to what the extension draws shows up as a diff.

### Check the pixels

Enable the `test-render` feature and use `App::rendered(&wasm, permissions, 800, 600)`; `screenshot()` returns the frame as composited, with `pixel(x, y)` and `save(path)`. It needs no display, so it runs in CI, but it builds SDL and so needs the engine's build prerequisites. Keep the feature out of your application: it turns on SDL's test mode for the whole build.

### Test with game-core or other modules

`App::with_kernel(kernel, &wasm)` takes a `Kernel` you composed yourself, with modules such as `game-core`, permissions, or budgets.

### Stand in for a module the test does not compose

An extension whose `init` sends to `web` fails without it. Register `Stub::new("web").reply(bytes)` on the kernel: it answers every send, and `received()` shows what was sent.

### Test a restart

Each `App` gets its own empty save folder. To test that state survives a restart, build both with `App::with_kernel`, each on `Kernel::new().saves_dir(dir).default_extension_permissions(Permissions::none().saved_state())` with the same `dir`. Without that grant nothing is saved.

## Reference

The calls, in the order a test uses them, are listed in [the feature's README](../../../crates/bones-engine/src/test/README.md#public-shape): `build`, `App::load`, `App::with_kernel`, `send`, `send_raw`, `request`, `step`, `published`, `messages`, `clear`, `frame_text`, `is_running`, `logs`, `Stub`.

## Test a native game or application

The harness above needs an extension. To test native code, compose the kernel without `.window(...)`, step it with [`.build()`](../app/composing.md#run-your-own-loop), and register a small module that records the topics you care about. [`Areas::check()`](../game-engine/area.md#check-every-area-in-a-build) finds mistakes in level data without running anything.

## Limits

- Headless means no renderer, `ui`, `web`, or `audio`; a send to one of them gets `unknown-endpoint`, and a publish to their topics is still recorded.
- Rendered `App`s take turns, one window per process; headless ones run alongside.

## Go deeper

- [WASM extensions](../extensions/wasm.md) — what is being tested.
- [Devtools](devtools.md) — the same checks against the running application.
