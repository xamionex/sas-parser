//! Salt and Sanctuary cosmetic catalogs, extracted from the game's initializer classes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkinDef {
    pub name: &'static str,
    pub male_texture: &'static str,
    pub female_texture: &'static str,
    pub male_eye_texture: &'static str,
    pub female_eye_texture: &'static str,
    pub eyebrows: bool,
}

pub const SKINS: [SkinDef; 14] = [
    SkinDef {
        name: "Kadanian",
        male_texture: "skin",
        female_texture: "skin2",
        male_eye_texture: "eyes",
        female_eye_texture: "eyes2",
        eyebrows: true,
    },
    SkinDef {
        name: "Dorian",
        male_texture: "skinf",
        female_texture: "skin2f",
        male_eye_texture: "eyesf",
        female_eye_texture: "eyes2f",
        eyebrows: true,
    },
    SkinDef {
        name: "Tristini",
        male_texture: "skinv",
        female_texture: "skin2v",
        male_eye_texture: "eyesv",
        female_eye_texture: "eyes2v",
        eyebrows: true,
    },
    SkinDef {
        name: "Karhii",
        male_texture: "skinl",
        female_texture: "skin2l",
        male_eye_texture: "eyesl",
        female_eye_texture: "eyes2l",
        eyebrows: true,
    },
    SkinDef {
        name: "Birian",
        male_texture: "skind",
        female_texture: "skin2d",
        male_eye_texture: "eyesd",
        female_eye_texture: "eyes2d",
        eyebrows: true,
    },
    SkinDef {
        name: "Askarian",
        male_texture: "skinl",
        female_texture: "skin2l",
        male_eye_texture: "eyesl",
        female_eye_texture: "eyes2l",
        eyebrows: true,
    },
    SkinDef {
        name: "Liveni",
        male_texture: "skind",
        female_texture: "skin2d",
        male_eye_texture: "eyesd",
        female_eye_texture: "eyes2d",
        eyebrows: true,
    },
    SkinDef {
        name: "Kulkaan",
        male_texture: "skino",
        female_texture: "skin2o",
        male_eye_texture: "eyeso",
        female_eye_texture: "eyes2o",
        eyebrows: true,
    },
    SkinDef {
        name: "Coastrock",
        male_texture: "skin",
        female_texture: "skin2",
        male_eye_texture: "eyes",
        female_eye_texture: "eyes2",
        eyebrows: true,
    },
    SkinDef {
        name: "Isle",
        male_texture: "skinl",
        female_texture: "skin2l",
        male_eye_texture: "eyesl",
        female_eye_texture: "eyes2l",
        eyebrows: true,
    },
    SkinDef {
        name: "Citadel",
        male_texture: "skin",
        female_texture: "skin2",
        male_eye_texture: "eyes",
        female_eye_texture: "eyes2",
        eyebrows: true,
    },
    SkinDef {
        name: "Jonas",
        male_texture: "skino",
        female_texture: "skin2o",
        male_eye_texture: "eyeso",
        female_eye_texture: "eyes2o",
        eyebrows: true,
    },
    SkinDef {
        name: "Green",
        male_texture: "skins",
        female_texture: "skin2s",
        male_eye_texture: "eyess",
        female_eye_texture: "eyes2s",
        eyebrows: false,
    },
    SkinDef {
        name: "Demon",
        male_texture: "sking",
        female_texture: "skin2g",
        male_eye_texture: "eyesg",
        female_eye_texture: "eyes2g",
        eyebrows: false,
    },
];

pub const SKIN_CLASSES: [&str; 2] = ["Male", "Female"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HairDef {
    pub name: &'static str,
    pub texture: Option<&'static str>,
    pub base_texture: Option<&'static str>,
    pub hat_texture: Option<&'static str>,
}

pub const HAIR: [HairDef; 25] = [
    HairDef {
        name: "Bald",
        texture: None,
        base_texture: None,
        hat_texture: None,
    },
    HairDef {
        name: "Short",
        texture: Some("hair_short"),
        base_texture: None,
        hat_texture: None,
    },
    HairDef {
        name: "Messy",
        texture: Some("hair_messy"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_messy"),
    },
    HairDef {
        name: "Dreads",
        texture: Some("hair_dreads"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_dreads"),
    },
    HairDef {
        name: "Emo",
        texture: Some("hair_emo"),
        base_texture: None,
        hat_texture: Some("hair_emo"),
    },
    HairDef {
        name: "Bob",
        texture: Some("hair_bob"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_bob"),
    },
    HairDef {
        name: "Crew",
        texture: Some("hair_crew"),
        base_texture: Some("hair_crew"),
        hat_texture: None,
    },
    HairDef {
        name: "Topknot",
        texture: Some("hair_topknot"),
        base_texture: Some("hair_short"),
        hat_texture: None,
    },
    HairDef {
        name: "Princess",
        texture: Some("hair_princess"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_princess"),
    },
    HairDef {
        name: "Buzz",
        texture: Some("hair_buzz"),
        base_texture: None,
        hat_texture: None,
    },
    HairDef {
        name: "Mohawk",
        texture: Some("hair_mohawk"),
        base_texture: Some("hair_buzz"),
        hat_texture: None,
    },
    HairDef {
        name: "Buns",
        texture: Some("hair_buns"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_buns"),
    },
    HairDef {
        name: "Spiky",
        texture: Some("hair_spiky"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_spiky"),
    },
    HairDef {
        name: "Shag",
        texture: Some("hair_shag"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_shag"),
    },
    HairDef {
        name: "Wavy",
        texture: Some("hair_wavy"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_wavy"),
    },
    HairDef {
        name: "Balding",
        texture: Some("hair_balding"),
        base_texture: Some("hair_buzz"),
        hat_texture: Some("hair_balding"),
    },
    HairDef {
        name: "Dual",
        texture: Some("hair_dual"),
        base_texture: Some("hair_short"),
        hat_texture: Some("hair_hat_dual"),
    },
    HairDef {
        name: "Cropped",
        texture: Some("hair_cropped"),
        base_texture: Some("hair_cropped"),
        hat_texture: None,
    },
    HairDef {
        name: "Firestarter",
        texture: Some("hair_firestarter"),
        base_texture: Some("hair_buzz"),
        hat_texture: None,
    },
    HairDef {
        name: "Shortfro",
        texture: Some("hair_shortfro"),
        base_texture: Some("hair_shortround"),
        hat_texture: None,
    },
    HairDef {
        name: "Short Round",
        texture: Some("hair_shortround"),
        base_texture: Some("hair_shortround"),
        hat_texture: None,
    },
    HairDef {
        name: "Dumbbob",
        texture: Some("hair_dumbbob"),
        base_texture: Some("hair_shortround"),
        hat_texture: None,
    },
    HairDef {
        name: "Hip",
        texture: Some("hair_hip"),
        base_texture: Some("hair_buzz"),
        hat_texture: Some("hair_hat_hip"),
    },
    HairDef {
        name: "Natural",
        texture: Some("hair_natural"),
        base_texture: Some("hair_cropped"),
        hat_texture: Some("hair_hat_natural"),
    },
    HairDef {
        name: "Smooth Dreads",
        texture: Some("hair_smoothdreads"),
        base_texture: Some("hair_cropped"),
        hat_texture: Some("hair_hat_smoothdreads"),
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorDef {
    pub name: &'static str,
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

pub const HAIR_COLORS: [ColorDef; 18] = [
    ColorDef {
        name: "Black",
        r: 0.1,
        g: 0.1,
        b: 0.1,
    },
    ColorDef {
        name: "Dark Brown",
        r: 0.21,
        g: 0.16,
        b: 0.1,
    },
    ColorDef {
        name: "Brown",
        r: 0.51,
        g: 0.36,
        b: 0.2,
    },
    ColorDef {
        name: "Ivory",
        r: 0.99,
        g: 0.98,
        b: 0.77,
    },
    ColorDef {
        name: "Blond",
        r: 0.99,
        g: 0.96,
        b: 0.44,
    },
    ColorDef {
        name: "Ginger",
        r: 0.9,
        g: 0.62,
        b: 0.34,
    },
    ColorDef {
        name: "Orange",
        r: 0.97,
        g: 0.4,
        b: 0.2,
    },
    ColorDef {
        name: "Auburn",
        r: 0.5,
        g: 0.13,
        b: 0.04,
    },
    ColorDef {
        name: "Gray",
        r: 0.3,
        g: 0.3,
        b: 0.3,
    },
    ColorDef {
        name: "Light Gray",
        r: 0.9,
        g: 0.9,
        b: 0.9,
    },
    ColorDef {
        name: "White",
        r: 1.0,
        g: 1.0,
        b: 1.0,
    },
    ColorDef {
        name: "Blue",
        r: 0.2,
        g: 0.3,
        b: 0.9,
    },
    ColorDef {
        name: "Magenta",
        r: 1.0,
        g: 0.0,
        b: 1.0,
    },
    ColorDef {
        name: "Green",
        r: 0.1,
        g: 0.9,
        b: 0.1,
    },
    ColorDef {
        name: "Red",
        r: 1.0,
        g: 0.1,
        b: 0.1,
    },
    ColorDef {
        name: "Purple",
        r: 0.42,
        g: 0.04,
        b: 0.59,
    },
    ColorDef {
        name: "Cyan",
        r: 0.0,
        g: 1.0,
        b: 0.75,
    },
    ColorDef {
        name: "Pink",
        r: 0.99,
        g: 0.79,
        b: 0.95,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeardDef {
    pub name: &'static str,
    pub texture: Option<&'static str>,
    pub base_texture: Option<&'static str>,
}

pub const BEARDS: [BeardDef; 11] = [
    BeardDef {
        name: "None",
        texture: None,
        base_texture: None,
    },
    BeardDef {
        name: "Beard",
        texture: Some("beard_beard"),
        base_texture: Some("beard_beard"),
    },
    BeardDef {
        name: "Goatee",
        texture: Some("beard_goatee"),
        base_texture: Some("beard_goatee"),
    },
    BeardDef {
        name: "Moustache",
        texture: Some("beard_moustache"),
        base_texture: Some("beard_moustache"),
    },
    BeardDef {
        name: "Epic",
        texture: Some("beard_epic"),
        base_texture: Some("beard_epic_trim"),
    },
    BeardDef {
        name: "True Goat",
        texture: Some("beard_truegoat"),
        base_texture: Some("beard_truegoat"),
    },
    BeardDef {
        name: "Full",
        texture: Some("beard_epic_trim"),
        base_texture: Some("beard_epic_trim"),
    },
    BeardDef {
        name: "Soul",
        texture: Some("beard_soul"),
        base_texture: Some("beard_soul"),
    },
    BeardDef {
        name: "Whiskers",
        texture: Some("beard_chops"),
        base_texture: Some("beard_beard"),
    },
    BeardDef {
        name: "Fancy Goat",
        texture: Some("beard_fancy"),
        base_texture: Some("beard_fancy_trim"),
    },
    BeardDef {
        name: "Hipster",
        texture: Some("beard_hipster"),
        base_texture: Some("beard_fancy_trim"),
    },
];

pub const EYE_COLORS: [ColorDef; 10] = [
    ColorDef {
        name: "Brown",
        r: 0.4,
        g: 0.3,
        b: 0.2,
    },
    ColorDef {
        name: "Gray",
        r: 0.5,
        g: 0.5,
        b: 0.5,
    },
    ColorDef {
        name: "Blue",
        r: 0.5,
        g: 0.6,
        b: 1.0,
    },
    ColorDef {
        name: "Green",
        r: 0.5,
        g: 1.0,
        b: 0.6,
    },
    ColorDef {
        name: "Silver",
        r: 1.0,
        g: 1.0,
        b: 1.0,
    },
    ColorDef {
        name: "Black",
        r: 0.1,
        g: 0.1,
        b: 0.1,
    },
    ColorDef {
        name: "Red",
        r: 1.0,
        g: 0.2,
        b: 0.2,
    },
    ColorDef {
        name: "Clear",
        r: 1.0,
        g: 1.0,
        b: 1.0,
    },
    ColorDef {
        name: "Light Blue",
        r: 0.7,
        g: 0.8,
        b: 1.0,
    },
    ColorDef {
        name: "Yellow",
        r: 1.0,
        g: 1.0,
        b: 0.2,
    },
];

pub fn skin(index: i32) -> Option<&'static SkinDef> {
    SKINS.get(index.max(0) as usize)
}

pub fn hair(index: i32) -> Option<&'static HairDef> {
    HAIR.get(index.max(0) as usize)
}

pub fn beard(index: i32) -> Option<&'static BeardDef> {
    BEARDS.get(index.max(0) as usize)
}

pub fn hair_color(index: i32) -> Option<&'static ColorDef> {
    HAIR_COLORS.get(index.max(0) as usize)
}

pub fn eye_color(index: i32) -> Option<&'static ColorDef> {
    EYE_COLORS.get(index.max(0) as usize)
}
