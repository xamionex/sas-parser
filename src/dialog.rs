use crate::utils::{SaveError, read_string, write_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::Cursor;

/// One dialog node inside an NPC's dialog tree. Nodes whose `store_script` is non-empty are shop menus:
/// the script is a list of "item" or "flag:item" entries (one per line) that the game passes to LevelBuySell.Activate.
#[derive(Debug, Clone)]
pub struct DialogNode {
    pub name: String,
    /// 13 localized text series (one per language).
    pub text: Vec<String>,
    pub node_options: Vec<NodeOption>,
    pub node_prechecks: Vec<NodePrecheck>,
    pub post_set_flag_str: String,
    pub post_goto: String,
    pub coop_give: bool,
    pub give_script: String,
    /// Shop inventory script: "item" or "flag:item" per line, or a command like "sell", "salvage", "split", "reroll".
    pub store_script: String,
    pub post_set_coop: bool,
    pub b_leave: bool,
}

#[derive(Debug, Clone)]
pub struct NodeOption {
    /// 13 localized option texts.
    pub text: Vec<String>,
    pub action: String,
    pub coop_action: String,
}

#[derive(Debug, Clone)]
pub struct NodePrecheck {
    pub precheck_flag: String,
    pub precheck_goto: String,
}

/// An NPC dialog tree from Dialog/data/dialog.zdx.
#[derive(Debug, Clone)]
pub struct NpcDialog {
    pub name: String,
    pub nodes: Vec<DialogNode>,
}

/// The full dialog catalog: all NPC dialogs, including merchant shop scripts.
#[derive(Debug, Clone, Default)]
pub struct DialogCatalog {
    pub npcs: Vec<NpcDialog>,
}

impl DialogCatalog {
    /// Parse a dialog.zdx file from raw bytes.
    pub fn load_from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let count = reader.read_i32::<LittleEndian>()?;
        let mut npcs = Vec::with_capacity(count.max(0) as usize);
        for _ in 0..count.max(0) {
            let name = read_string(&mut reader)?;
            let node_count = reader.read_i32::<LittleEndian>()?;
            let mut nodes = Vec::with_capacity(node_count.max(0) as usize);
            for _ in 0..node_count.max(0) {
                nodes.push(read_node(&mut reader)?);
            }
            npcs.push(NpcDialog { name, nodes });
        }
        Ok(Self { npcs })
    }

    /// Serialize back to dialog.zdx bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut buf = Vec::new();
        buf.write_i32::<LittleEndian>(self.npcs.len() as i32)?;
        for npc in &self.npcs {
            write_string(&mut buf, &npc.name)?;
            buf.write_i32::<LittleEndian>(npc.nodes.len() as i32)?;
            for node in &npc.nodes {
                write_node(&mut buf, node)?;
            }
        }
        Ok(buf)
    }

    /// Find an NPC by name.
    pub fn find_npc(&self, name: &str) -> Option<&NpcDialog> {
        self.npcs.iter().find(|n| n.name == name)
    }

    /// Find an NPC by name (mutable).
    pub fn find_npc_mut(&mut self, name: &str) -> Option<&mut NpcDialog> {
        self.npcs.iter_mut().find(|n| n.name == name)
    }
}

fn read_node(reader: &mut Cursor<&[u8]>) -> Result<DialogNode, SaveError> {
    let name = read_string(reader)?;
    let mut text = Vec::with_capacity(13);
    for _ in 0..13 {
        text.push(read_string(reader)?);
    }
    let opt_count = reader.read_i32::<LittleEndian>()?;
    let mut node_options = Vec::with_capacity(opt_count.max(0) as usize);
    for _ in 0..opt_count.max(0) {
        let mut opt_text = Vec::with_capacity(13);
        for _ in 0..13 {
            opt_text.push(read_string(reader)?);
        }
        let action = read_string(reader)?;
        let coop_action = read_string(reader)?;
        node_options.push(NodeOption {
            text: opt_text,
            action,
            coop_action,
        });
    }
    let pre_count = reader.read_i32::<LittleEndian>()?;
    let mut node_prechecks = Vec::with_capacity(pre_count.max(0) as usize);
    for _ in 0..pre_count.max(0) {
        let precheck_flag = read_string(reader)?;
        let precheck_goto = read_string(reader)?;
        node_prechecks.push(NodePrecheck {
            precheck_flag,
            precheck_goto,
        });
    }
    let post_set_flag_str = read_string(reader)?;
    let post_goto = read_string(reader)?;
    let coop_give = reader.read_u8()? != 0;
    let give_script = read_string(reader)?;
    let store_script = read_string(reader)?;
    let post_set_coop = reader.read_u8()? != 0;
    let b_leave = reader.read_u8()? != 0;
    Ok(DialogNode {
        name,
        text,
        node_options,
        node_prechecks,
        post_set_flag_str,
        post_goto,
        coop_give,
        give_script,
        store_script,
        post_set_coop,
        b_leave,
    })
}

fn write_node(buf: &mut Vec<u8>, node: &DialogNode) -> Result<(), SaveError> {
    write_string(buf, &node.name)?;
    for t in &node.text {
        write_string(buf, t)?;
    }
    buf.write_i32::<LittleEndian>(node.node_options.len() as i32)?;
    for opt in &node.node_options {
        for t in &opt.text {
            write_string(buf, t)?;
        }
        write_string(buf, &opt.action)?;
        write_string(buf, &opt.coop_action)?;
    }
    buf.write_i32::<LittleEndian>(node.node_prechecks.len() as i32)?;
    for pre in &node.node_prechecks {
        write_string(buf, &pre.precheck_flag)?;
        write_string(buf, &pre.precheck_goto)?;
    }
    write_string(buf, &node.post_set_flag_str)?;
    write_string(buf, &node.post_goto)?;
    buf.write_u8(node.coop_give as u8)?;
    write_string(buf, &node.give_script)?;
    write_string(buf, &node.store_script)?;
    buf.write_u8(node.post_set_coop as u8)?;
    buf.write_u8(node.b_leave as u8)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_dialog() {
        let data = std::fs::read(
            "/home/petar/.local/share/Steam/steamapps/common/Project Mage/Dialog/data/dialog.zdx",
        )
        .unwrap();
        let cat = DialogCatalog::load_from_bytes(&data).unwrap();
        assert_eq!(cat.npcs.len(), 63);
        let merchant = cat.find_npc("merchant").unwrap();
        let buy = merchant.nodes.iter().find(|n| n.name == "buy").unwrap();
        assert!(buy.store_script.contains("arrowhead"));
        let bytes = cat.to_bytes().unwrap();
        assert_eq!(bytes.len(), data.len());
        let cat2 = DialogCatalog::load_from_bytes(&bytes).unwrap();
        assert_eq!(cat2.npcs.len(), 63);
    }
}
