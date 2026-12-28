# Example: dashboard with a web page

This page follows two extensions that work together: one measures, the other shows the numbers on a [web page](../app/web.md) inside the application's window. The code is [dashboard-demo](../../../examples/extensions/dashboard-demo/README.md) and [metrics-demo](../../../examples/extensions/metrics-demo/README.md).

## Run it

From the root of the **bones** repository:

```sh
cargo xtask example dashboard-demo
examples/extensions/dashboard-demo/dist/extension-host
```

The numbers change by themselves. A click asks for their history.

## The parts

| Part                    | Does                                                                              |
| ----------------------- | --------------------------------------------------------------------------------- |
| the metrics extension   | publishes new numbers on `metrics/updated`, and answers a question about the past |
| the dashboard extension | owns the page, and decides what the page may see and ask                          |
| the page                | HTML and JavaScript, built into the dashboard extension                           |
| the `web` module        | shows the page, and carries JSON between it and its owner                         |

`metrics/updated` is a topic these two agreed on. **bones** does not know it.

## Start

1. In `init` the dashboard subscribes to `web/*` and `metrics/updated`, and asks the `web` endpoint to open its page.
2. The page loads and posts `{"ready": true}`. Only now can it receive data, so until then the dashboard keeps just the latest numbers.

It does not subscribe to the frame. Between two messages it costs nothing.

## One question from the page

New numbers are pushed: whenever `metrics/updated` arrives, the dashboard passes it to the page. The history is asked for:

```mermaid
sequenceDiagram
    participant P as page
    participant D as dashboard
    participant M as metrics
    P->>D: question
    D->>M: direct send
    M-->>D: reply
    D->>P: history
```

1. The page posts `{"get": "history"}`. The `web` module publishes it as `web/page-message`, with the owner and the panel.
2. The dashboard checks that the message is from its own panel, and sends the question to `metrics_demo`.
3. It checks that the reply is valid JSON, and sends it to the page.

When the metrics extension is missing or answers nonsense, the dashboard sends the page an error in JSON. The page always gets an answer it can read.

## What to know when you build your own

- **The page reaches nothing by itself.** Everything passes through the extension that owns it, so that is the place to check what a page may do.
- **Check owner and panel.** Every subscriber of `web/page-message` receives the messages of every page.
- **Opening can fail.** Without the web module the send fails at once with `UnknownEndpoint`; a later problem arrives as `web/panel-failed`. Log both.
- **The page closes with its owner.** When the extension stops or faults, **bones** closes its panels.
