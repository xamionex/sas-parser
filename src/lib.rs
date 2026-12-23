use std::sync::atomic::{AtomicBool, Ordering};

static LOOT_LOGGING_ENABLED: AtomicBool = AtomicBool::new(cfg!(debug_assertions));
static MONSTER_LOGGING_ENABLED: AtomicBool = AtomicBool::new(cfg!(debug_assertions));

pub fn set_loot_logging_enabled(enabled: bool) {
    LOOT_LOGGING_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn set_monster_logging_enabled(enabled: bool) {
    MONSTER_LOGGING_ENABLED.store(enabled, Ordering::Relaxed);
}

// Helper for conditional logging
#[macro_export]
macro_rules! log_loot {
    ($($arg:tt)*) => {
        if $crate::LOOT_LOGGING_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!($($arg)*);
        }
    };
}

#[macro_export]
macro_rules! log_monster {
    ($($arg:tt)*) => {
        if $crate::MONSTER_LOGGING_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!($($arg)*);
        }
    };
}

pub mod charclass_sas2;
pub mod cosmetics;
pub mod dialog;
pub mod game;
pub mod loot_catalog;
pub mod loot_names;
pub mod map;
pub mod missions;
pub mod monster_catalog;
pub mod sas1;
pub mod sidecars;
pub mod sjson;
pub mod skilltree;
mod utils;
pub mod value_expr;
pub mod xnb_loader;

pub mod char_def;
pub mod monster_names;
pub mod subflags;
pub mod types;
pub mod xtexture;

pub use game::{Edition, Game, GameSave, detect_game_folder, detect_save_game};
pub use types::{Bestiary, BestiaryBeast, Equipment, Item, PlayerFlags, SaveData, Stats};
