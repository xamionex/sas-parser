fn main() {
    let path = std::path::Path::new("/home/petar/.local/share/Steam/steamapps/common/Project Mage/Loot/data/loot.zls");
    let data = std::fs::read(path).unwrap();
    let catalog = sas_parser::loot_catalog::LootCatalog::load_from_bytes(&data).unwrap();
    for def in &catalog.loot_defs {
        let title = def.title.first().cloned().unwrap_or_default();
        if def.name.to_lowercase().contains("silver") || title.to_lowercase().contains("silver") {
            println!("{:24} img={} title={:?}", def.name, def.img, title);
        }
    }
}
