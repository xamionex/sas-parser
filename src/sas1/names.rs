//! Human-readable names for Salt and Sanctuary creeds, NPCs, merchants and sanctuaries.

pub const CREED_NAMES: [&str; 10] = [
    "None",
    "Mountainsmiths",
    "Devara's Light",
    "The Three",
    "Stone Roots",
    "Order of the Betrayer",
    "House of Splendor",
    "Fool and the Prophet",
    "Fire and Sky",
    "Coven of Dust",
];

pub fn creed_name(index: i32) -> &'static str {
    CREED_NAMES
        .get(index.max(0) as usize)
        .copied()
        .unwrap_or("Unknown")
}

pub const NPC_MONSTER_NAMES: [&str; 22] = [
    "masterless",
    "nomad",
    "wisewoman",
    "jester",
    "despondent",
    "oldman",
    "oldgreg",
    "memories",
    "zenfern",
    "choppy",
    "shellshop",
    "catmerch",
    "scarecrow",
    "shipcaptain",
    "boatman",
    "rightboatman",
    "domefriend",
    "swampfriend",
    "treelady",
    "dark_gatekeeper",
    "princess",
    "princess_maid",
];

pub fn npc_monster_name(index: usize) -> Option<&'static str> {
    NPC_MONSTER_NAMES.get(index).copied()
}

pub const MERCHANT_NAMES: [&str; 9] = [
    "Off",
    "Priest",
    "Merchant",
    "Blacksmith",
    "Mage",
    "Alchemist",
    "Guide",
    "Leader",
    "Sellsword",
];

pub fn merchant_name(index: i32) -> &'static str {
    MERCHANT_NAMES
        .get(index.max(0) as usize)
        .copied()
        .unwrap_or("Unknown")
}

/// Sanctuary index to the area name used by the game's fast travel list.
pub const SANCTUARY_NAMES: [&str; 32] = [
    "Shivering Shore",
    "Village of Smiles",
    "Bandits' Pass",
    "Castle of Storms",
    "Sunken Keep",
    "Red Hall of Cages",
    "The Watching Woods",
    "Hager's Cavern",
    "Mire of Stench",
    "Dome of the Forgotten",
    "Mal's Floating Castle",
    "Cran's Pass",
    "The Far Beach",
    "Fort-Beyond-The-Mire",
    "Siam Lake",
    "Pitchwoods",
    "Ziggurat of Dust",
    "The Festering Banquet",
    "The Ruined Temple",
    "Sunken Keep",
    "Red Hall of Cages",
    "Dome of the Forgotten",
    "Salt Alkymancery",
    "Mire of Stench",
    "Castle of Storms",
    "Hager's Cavern",
    "Crypt of Dead Gods",
    "Crypt of Dead Gods",
    "Crypt of Dead Gods",
    "Pitchwoods",
    "The Ruined Temple",
    "The Blackest Vault",
];

pub fn sanctuary_name(index: usize) -> Option<&'static str> {
    SANCTUARY_NAMES.get(index).copied()
}
