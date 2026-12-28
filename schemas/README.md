# Data format schemas

JSON Schemas of the files a game writes by hand, made from the Rust types that read them. A field's name, type, default, and meaning are written once, in the type's doc comments, and appear here and in the user guide's reference tables.

| Schema                                                       | Format                                                       | Made from                                                            |
| ------------------------------------------------------------ | ------------------------------------------------------------ | -------------------------------------------------------------------- |
| [game-engine-area.schema.json](game-engine-area.schema.json) | an area's `area.json`, with its prefabs and placements       | `bones_engine::game_engine::area`, `AreaFile` and the types it holds |
| [game-engine-ui.schema.json](game-engine-ui.schema.json)     | a game-ui screen document, with its nodes, styles, and theme | `bones_engine::game_engine::ui`, `Document` and the types it holds   |

## Use one in an editor

Associate the schema of your engine version with your files in the editor's settings, for example in VS Code's `settings.json`. Replace `<version>` with the version of `bones-engine` in your `Cargo.lock`, such as `7.0.0`:

```json
"json.schemas": [
  {
    "fileMatch": ["**/areas/*/area.json"],
    "url": "https://raw.githubusercontent.com/an-dr/bones/v<version>/schemas/game-engine-area.schema.json"
  }
]
```

These URLs work for `7.0.0` and later. An area file refuses fields it does not know, `$schema` included, so name the schema in the editor rather than in the file.

A program reads the same schemas from the engine it links: `bones_engine::game_engine::area::schema_json()` and `bones_engine::game_engine::ui::schema_json()`.

## Change one

Change the type or its doc comment, then run `cargo xtask schemas` and `cargo xtask guide`. The engine's tests fail while a committed schema differs from its types, and the workspace tests fail while a guide table differs from its schema.
