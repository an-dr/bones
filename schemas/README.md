# Data format schemas

JSON Schemas of the files a game writes by hand, made from the Rust types that read them. A field's name, type, default, and meaning are written once, in the type's doc comments, and appear here and in the user guide's reference tables.

| Schema                                     | Format                                                       | Made from                                                   |
| ------------------------------------------ | ------------------------------------------------------------ | ----------------------------------------------------------- |
| [area.schema.json](area.schema.json)       | an area's `area.json`, with its prefabs and placements       | `bones-game-engine-area`, `AreaFile` and the types it holds |
| [game-ui.schema.json](game-ui.schema.json) | a game-ui screen document, with its nodes, styles, and theme | `bones-game-engine-ui`, `Document` and the types it holds   |

## Use one in an editor

Associate the schema with your files in the editor's settings, for example in VS Code's `settings.json`:

```json
"json.schemas": [{"fileMatch": ["**/areas/*/area.json"], "url": "./vendor/bones/schemas/area.schema.json"}]
```

An area file refuses fields it does not know, `$schema` included, so name the schema in the editor rather than in the file.

## Change one

Change the type or its doc comment, then run `cargo xtask schemas` and `cargo xtask guide`. Each crate's tests fail while its committed schema differs from its types, and the workspace tests fail while a guide table differs from its schema.
