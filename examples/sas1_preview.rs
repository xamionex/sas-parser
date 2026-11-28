use sas_parser::sas1::{cosmetics, sprite};
use std::path::Path;

fn main() {
    let root = std::env::args()
        .nth(1)
        .expect("usage: sas1_preview <game root> [output dir]");
    let output = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "/tmp/opencode".to_string());
    let root = Path::new(&root);

    let sheets = sprite::load_sheets(root).expect("load master.zcm");
    let mut renderer = sprite::SpriteRenderer::new(root, sheets);

    let golem = sprite::load_char_def(root, "golem", false).expect("load golem");
    let image = renderer
        .monster_preview(&golem, Some("golem"), 1.0)
        .expect("render golem");
    let path = Path::new(&output).join("rust_golem.png");
    image.save(&path).expect("save golem");
    println!("{path:?} {}x{}", image.width(), image.height());

    let skin = sprite::load_char_def(root, "skin", false).expect("load skin");
    let image = renderer
        .player_preview(
            &skin,
            &cosmetics::SKINS[0],
            false,
            1,
            1,
            0,
            0,
            0,
            1.0,
        )
        .expect("render player");
    let path = Path::new(&output).join("rust_player.png");
    image.save(&path).expect("save player");
    println!("{path:?} {}x{}", image.width(), image.height());
}
