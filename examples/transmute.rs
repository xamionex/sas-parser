use sas_parser::sas1::DialogCatalog;
fn main() {
    let path = std::path::Path::new("/mnt/Skyabridged/steamapps/common/Salt and Sanctuary/dialog/data/enhanced/dialog.zdx");
    let catalog = DialogCatalog::load(path).unwrap();
    for npc in &catalog.npcs {
        for node in &npc.nodes {
            if node.name.to_lowercase().contains("transmute") || node.name.to_lowercase().contains("upgrade") {
                println!("npc={} node={} script={:?}", npc.name, node.name, node.store_script);
            }
        }
    }
    // Also print command-only node names to see categories.
    let mut names = std::collections::BTreeSet::new();
    for npc in &catalog.npcs {
        for node in &npc.nodes {
            if !node.store_script.is_empty() {
                let first = node.store_script[0].split_whitespace().next().unwrap_or("").to_string();
                names.insert(first);
            }
        }
    }
    println!("first-token commands: {:?}", names);
}
