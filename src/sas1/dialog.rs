//! Salt and Sanctuary dialog catalog (`dialog/data/{classic,enhanced}/dialog.zdx`).
//!
//! The file is a .NET BinaryWriter stream. Every NPC has a fixed name and node list. Every node
//! stores 13 raw localized text strings, exactly five option slots, exactly four flag prechecks,
//! a post flag and goto, then the give and store scripts. The store script drives merchant shops:
//! one item or command per line, with optional `creedLevel:item` or `flag|item` conditions.
use crate::utils::{SaveError, read_string, write_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

pub const DIALOG_LANGUAGES: usize = 13;
pub const DIALOG_OPTION_SLOTS: usize = 5;
pub const DIALOG_PRECHECK_SLOTS: usize = 4;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DialogOption {
    /// Raw localized option text, one entry per language. Written back unchanged.
    pub text: Vec<String>,
    pub action: String,
    pub coop_action: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DialogNode {
    pub name: String,
    /// Raw localized node text, one entry per language. Written back unchanged.
    pub text: Vec<String>,
    /// All five option slots, including the empty ones. The game filters empty options after reading.
    pub options: Vec<DialogOption>,
    /// Four (flag, goto) precheck pairs.
    pub prechecks: Vec<(String, String)>,
    pub post_set_flag: String,
    pub post_goto: String,
    pub give_script: Vec<String>,
    /// Original raw give script. Used to preserve the exact line separators on untouched nodes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub give_script_raw: String,
    /// Merchant shop script. One entry per line.
    pub store_script: Vec<String>,
    /// Original raw store script. Used to preserve the exact line separators on untouched nodes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub store_script_raw: String,
}

impl DialogNode {
    /// Replace the store script and drop the original raw form so the new lines are serialized.
    pub fn set_store_script(&mut self, lines: Vec<String>) {
        self.store_script = lines;
        self.store_script_raw.clear();
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct NpcDialog {
    pub name: String,
    pub nodes: Vec<DialogNode>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DialogCatalog {
    pub npcs: Vec<NpcDialog>,
}

impl DialogCatalog {
    pub fn load(path: &Path) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let count = reader.read_i32::<LittleEndian>()?;
        if count < 0 || count > 100_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid dialog NPC count {count}"
            )));
        }
        let mut npcs = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let name = read_string(&mut reader)?;
            let node_count = reader.read_i32::<LittleEndian>()?;
            if node_count < 0 || node_count > 1_000_000 {
                return Err(SaveError::InvalidData(format!(
                    "invalid dialog node count {node_count}"
                )));
            }
            let mut nodes = Vec::with_capacity(node_count as usize);
            for _ in 0..node_count {
                nodes.push(read_node(&mut reader)?);
            }
            npcs.push(NpcDialog { name, nodes });
        }
        Ok(Self { npcs })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.npcs.len() as i32)?;
        for npc in &self.npcs {
            write_string(&mut out, &npc.name)?;
            out.write_i32::<LittleEndian>(npc.nodes.len() as i32)?;
            for node in &npc.nodes {
                write_node(&mut out, node)?;
            }
        }
        Ok(out)
    }

    pub fn find_npc(&self, name: &str) -> Option<&NpcDialog> {
        self.npcs.iter().find(|npc| npc.name == name)
    }

    pub fn find_npc_mut(&mut self, name: &str) -> Option<&mut NpcDialog> {
        self.npcs.iter_mut().find(|npc| npc.name == name)
    }
}

/// Every node of `working` that is new or differs from `vanilla`.
/// The raw scripts only record line separators, so a difference there does not count.
pub fn dialog_delta(vanilla: &DialogCatalog, working: &DialogCatalog) -> DialogCatalog {
    let plain = |node: &DialogNode| DialogNode {
        give_script_raw: String::new(),
        store_script_raw: String::new(),
        ..node.clone()
    };
    let mut delta = DialogCatalog::default();
    for npc in &working.npcs {
        let known = vanilla.find_npc(&npc.name);
        let nodes: Vec<DialogNode> = npc
            .nodes
            .iter()
            .filter(|node| {
                known
                    .and_then(|npc| npc.nodes.iter().find(|known| known.name == node.name))
                    .is_none_or(|known| plain(known) != plain(node))
            })
            .cloned()
            .collect();
        if !nodes.is_empty() {
            delta.npcs.push(NpcDialog {
                name: npc.name.clone(),
                nodes,
            });
        }
    }
    delta
}

/// Overlay a dialog delta on top of a full catalog. Matches NPCs by name and nodes by node name.
pub fn merge_dialog(base: &mut DialogCatalog, delta: &DialogCatalog) {
    for npc in &delta.npcs {
        if let Some(existing) = base.find_npc_mut(&npc.name) {
            for node in &npc.nodes {
                if let Some(existing_node) = existing
                    .nodes
                    .iter_mut()
                    .find(|candidate| candidate.name == node.name)
                {
                    *existing_node = node.clone();
                } else {
                    existing.nodes.push(node.clone());
                }
            }
        } else {
            base.npcs.push(npc.clone());
        }
    }
}

fn read_node<R: Read>(reader: &mut R) -> Result<DialogNode, SaveError> {
    let name = read_string(reader)?;
    let mut text = Vec::with_capacity(DIALOG_LANGUAGES);
    for _ in 0..DIALOG_LANGUAGES {
        text.push(read_string(reader)?);
    }

    let mut options = Vec::with_capacity(DIALOG_OPTION_SLOTS);
    for _ in 0..DIALOG_OPTION_SLOTS {
        let mut option_text = Vec::with_capacity(DIALOG_LANGUAGES);
        for _ in 0..DIALOG_LANGUAGES {
            option_text.push(read_string(reader)?);
        }
        let action = read_string(reader)?;
        let coop_action = read_string(reader)?;
        options.push(DialogOption {
            text: option_text,
            action,
            coop_action,
        });
    }

    let mut prechecks = Vec::with_capacity(DIALOG_PRECHECK_SLOTS);
    for _ in 0..DIALOG_PRECHECK_SLOTS {
        prechecks.push((read_string(reader)?, read_string(reader)?));
    }

    let post_set_flag = read_string(reader)?;
    let post_goto = read_string(reader)?;
    let give_script_raw = read_string(reader)?;
    let give_script = parse_script(&give_script_raw);
    let store_script_raw = read_string(reader)?;
    let store_script = parse_script(&store_script_raw);

    Ok(DialogNode {
        name,
        text,
        options,
        prechecks,
        post_set_flag,
        post_goto,
        give_script,
        give_script_raw,
        store_script,
        store_script_raw,
    })
}

fn write_node<W: Write>(writer: &mut W, node: &DialogNode) -> Result<(), SaveError> {
    write_string(writer, &node.name)?;
    for index in 0..DIALOG_LANGUAGES {
        write_string(
            writer,
            node.text.get(index).map(String::as_str).unwrap_or(""),
        )?;
    }
    for index in 0..DIALOG_OPTION_SLOTS {
        let empty = DialogOption {
            text: vec![String::new(); DIALOG_LANGUAGES],
            action: String::new(),
            coop_action: String::new(),
        };
        let option = node.options.get(index).unwrap_or(&empty);
        for language in 0..DIALOG_LANGUAGES {
            write_string(
                writer,
                option.text.get(language).map(String::as_str).unwrap_or(""),
            )?;
        }
        write_string(writer, &option.action)?;
        write_string(writer, &option.coop_action)?;
    }
    for index in 0..DIALOG_PRECHECK_SLOTS {
        let (flag, goto) = node.prechecks.get(index).cloned().unwrap_or_default();
        write_string(writer, &flag)?;
        write_string(writer, &goto)?;
    }
    write_string(writer, &node.post_set_flag)?;
    write_string(writer, &node.post_goto)?;
    write_script(writer, &node.give_script, &node.give_script_raw)?;
    write_script(writer, &node.store_script, &node.store_script_raw)?;
    Ok(())
}

fn parse_script(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        return Vec::new();
    }
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    normalized
        .split('\n')
        .map(|line| line.to_string())
        .collect()
}

fn write_script<W: Write>(writer: &mut W, lines: &[String], raw: &str) -> Result<(), SaveError> {
    if !raw.is_empty() && parse_script(raw) == lines {
        write_string(writer, raw)?;
    } else {
        write_string(writer, &lines.join("\r\n"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> DialogCatalog {
        DialogCatalog {
            npcs: vec![NpcDialog {
                name: "merchant_iron".into(),
                nodes: vec![DialogNode {
                    name: "store".into(),
                    text: vec!["Hello".into(); DIALOG_LANGUAGES],
                    options: {
                        let empty = DialogOption {
                            text: vec![String::new(); DIALOG_LANGUAGES],
                            action: String::new(),
                            coop_action: String::new(),
                        };
                        let mut options = vec![empty; DIALOG_OPTION_SLOTS];
                        options[0].text = vec!["Buy".into(); DIALOG_LANGUAGES];
                        options[0].action = "buy".into();
                        options[1].text = vec!["Leave".into(); DIALOG_LANGUAGES];
                        options
                    },
                    prechecks: {
                        let mut prechecks =
                            vec![(String::new(), String::new()); DIALOG_PRECHECK_SLOTS];
                        prechecks[0] = ("visited".into(), "store2".into());
                        prechecks
                    },
                    post_set_flag: "met".into(),
                    post_goto: "store".into(),
                    give_script: vec!["item sword".into()],
                    give_script_raw: "item sword".into(),
                    store_script: vec![
                        "returnlevel store".into(),
                        "sword".into(),
                        "2:shield".into(),
                        "flag|armor_bought".into(),
                    ],
                    store_script_raw: "returnlevel store\r\nsword\r\n2:shield\r\nflag|armor_bought"
                        .into(),
                }],
            }],
        }
    }

    #[test]
    fn round_trip_preserves_all_fields() {
        let source = catalog();
        let bytes = source.to_bytes().unwrap();
        let parsed = DialogCatalog::from_bytes(&bytes).unwrap();
        assert_eq!(parsed, source);
        assert_eq!(parsed.to_bytes().unwrap(), bytes);
    }

    #[test]
    fn delta_only_contains_changed_nodes() {
        let vanilla = catalog();
        let mut working = vanilla.clone();
        working.npcs[0].nodes[0].store_script.push("2:sword".into());
        let delta = dialog_delta(&vanilla, &working);
        assert_eq!(delta.npcs.len(), 1);
        assert_eq!(delta.npcs[0].nodes.len(), 1);
        assert_eq!(delta.npcs[0].nodes[0].name, "store");

        let mut merged = vanilla.clone();
        merge_dialog(&mut merged, &delta);
        assert_eq!(
            merged.npcs[0].nodes[0].store_script,
            working.npcs[0].nodes[0].store_script
        );

        let mut working = vanilla.clone();
        working.npcs[0].nodes[0].store_script_raw.clear();
        assert!(dialog_delta(&vanilla, &working).npcs.is_empty());
        working.npcs[0].nodes[0].text[0] = "New text".into();
        assert_eq!(dialog_delta(&vanilla, &working).npcs[0].nodes.len(), 1);
    }
}
