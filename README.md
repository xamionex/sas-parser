# sas-parser

Parser and writer for Salt and Sanctuary and Salt and Sacrifice data.

This is the shared backend for `sas-save-editor` and `sas-resalinated`. It detects the game
from the save header or the game folder layout and exposes both models without loading the game.

## Salt and Sanctuary

- `datN.slv` saves: full player state, 10,000 inventory slots, equipment, cosmetics, beasts,
  flags, sanctuaries, creeds, dropped salt and salt statue. Legacy 1,024-slot saves are read and
  upgraded on write.
- `datN.rand` randomizer extensions.
- `loot/data/{classic,enhanced}/loot.zlx` catalogs.
- `monsters/data/{classic,enhanced}/monsters.zox` catalogs.
- `texturesheet/data/master.zcm` texture sheets and sprite cells.
- `character/data/**/*.zsx` character definitions and animation keyframes.
- `skilltree/data/{classic,enhanced}/skilltree.zsx` skill trees.
- Cosmetic catalog tables and a software sprite compositor for item icons, monsters and player
  previews.
- XNB textures, fonts, effects, sounds and bitmap fonts, including DXT1, DXT3 and DXT5.

## Salt and Sacrifice

- Versioned, hashed and XOR-obfuscated saves, including modded and salt-guard variants.
- Loot (`Loot/data/loot.zls`), monster (`Monsters/data/monsters.zms`), dialog, mission
  (`Missions/data/missions.zms`, read only) and map data.
- `Content/gfx/master.zcm` with subflags, character definitions and skill trees.
- Cosmetic catalogs and the existing monster sprite assembly used by the editor.

## Common API

    use sas_parser::{Game, GameSave};
    let save = GameSave::load(path)?;
    match save {
        GameSave::Sas1(s) => { /* SaS1 */ }
        GameSave::Sas2(s) => { /* SaS2 */ }
    }

    let game = sas_parser::detect_game_folder(root);
    let sheets = sas_parser::sas1::TextureSheetCatalog::load(&master_zcm)?;

## Examples

Render a SaS1 monster and player from the game folders:

    cargo run --release --example sas1_preview -- "/path/to/Salt and Sanctuary" /tmp/out

## Build

    cargo build --release

The release profile must unwind if you rely on the XNB panic guard, so do not enable
`panic = "abort"` in binaries that use the texture loader.
