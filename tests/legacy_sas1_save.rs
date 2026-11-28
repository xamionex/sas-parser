use byteorder::{LittleEndian, WriteBytesExt};
use sas_parser::sas1::{SaveData, INVENTORY_SLOTS, LEGACY_INVENTORY_SLOTS};

/// Matches .NET BinaryWriter.Write(string): 7-bit encoded byte length, then UTF-8.
fn write_string(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    let mut length = bytes.len();
    loop {
        let mut byte = (length & 0x7f) as u8;
        length >>= 7;
        if length != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if length == 0 {
            break;
        }
    }
    out.extend_from_slice(bytes);
}

fn write_equipped(out: &mut Vec<u8>) {
    out.write_i32::<LittleEndian>(-1).unwrap();
    out.write_i32::<LittleEndian>(-1).unwrap();
    out.write_i32::<LittleEndian>(-1).unwrap();
}

#[test]
fn reads_legacy_save_with_1024_inventory_slots() {
    let mut out = Vec::new();
    out.write_i32::<LittleEndian>(29).unwrap();
    write_string(&mut out, "Legacy");
    out.push(0);
    out.write_i32::<LittleEndian>(5).unwrap();
    out.write_i32::<LittleEndian>(6).unwrap();
    out.write_i32::<LittleEndian>(7).unwrap();
    out.write_i32::<LittleEndian>(8).unwrap();
    out.write_i32::<LittleEndian>(9).unwrap();
    out.write_i64::<LittleEndian>(123_456).unwrap();
    out.write_i32::<LittleEndian>(2).unwrap();
    out.write_i32::<LittleEndian>(3).unwrap();
    out.write_i32::<LittleEndian>(4).unwrap();
    for value in [1.0f32, 2.0, 3.0, 4.0] {
        out.write_f32::<LittleEndian>(value).unwrap();
    }

    out.write_i32::<LittleEndian>(7).unwrap();
    for _ in 0..30 {
        out.write_i32::<LittleEndian>(1).unwrap();
    }
    for _ in 0..500 {
        out.write_i32::<LittleEndian>(0).unwrap();
    }
    for _ in 0..2 {
        out.write_i32::<LittleEndian>(0).unwrap();
    }

    for value in 0..10 {
        out.write_i32::<LittleEndian>(value).unwrap();
    }
    for _ in 0..40 {
        out.write_i32::<LittleEndian>(0).unwrap();
    }
    for _ in 0..10 {
        out.write_i32::<LittleEndian>(0).unwrap();
    }
    for _ in 0..32 {
        out.write_i32::<LittleEndian>(0).unwrap();
    }

    out.write_i32::<LittleEndian>(0).unwrap();
    out.write_i32::<LittleEndian>(12_345).unwrap();
    out.write_i32::<LittleEndian>(678).unwrap();

    for value in 0..7 {
        out.write_i32::<LittleEndian>(value).unwrap();
    }

    for _ in 0..26 {
        write_equipped(&mut out);
    }
    out.push(0);
    out.push(0);
    for _ in 0..4 {
        out.write_i32::<LittleEndian>(0).unwrap();
    }

    for slot in 0..LEGACY_INVENTORY_SLOTS {
        if slot == LEGACY_INVENTORY_SLOTS - 1 {
            out.push(1);
            write_string(&mut out, "legacy_sword");
            out.write_f32::<LittleEndian>(50.0).unwrap();
            out.write_i32::<LittleEndian>(1).unwrap();
            out.write_i32::<LittleEndian>(0).unwrap();
            out.write_i32::<LittleEndian>(0).unwrap();
            out.write_i32::<LittleEndian>(0).unwrap();
            out.write_i32::<LittleEndian>(0).unwrap();
        } else {
            out.push(0);
        }
    }

    out.write_i32::<LittleEndian>(0).unwrap();
    out.write_i32::<LittleEndian>(0).unwrap();
    for _ in 0..40 {
        out.write_i32::<LittleEndian>(0).unwrap();
        out.write_i32::<LittleEndian>(0).unwrap();
        for _ in 0..4 {
            out.write_i32::<LittleEndian>(0).unwrap();
        }
    }
    out.push(0);
    out.push(0);

    let save = SaveData::from_bytes(&out).expect("legacy save should parse");
    assert_eq!(save.name, "Legacy");
    assert!(!save.is_enhanced);
    assert_eq!(save.salt, 12_345);
    assert_eq!(save.stats.level, 7);
    assert_eq!(save.stats.item_class[0], 1);
    assert_eq!(save.inventory.len(), INVENTORY_SLOTS);
    let item = save.inventory[LEGACY_INVENTORY_SLOTS - 1]
        .as_ref()
        .expect("slot 1023 item");
    assert_eq!(item.name, "legacy_sword");
    assert!(save.inventory[0].is_none());
    assert!(save.inventory[INVENTORY_SLOTS - 1].is_none());

    let upgraded = save.to_bytes().expect("legacy save should write");
    let reparsed = SaveData::from_bytes(&upgraded).expect("upgraded save should parse");
    assert_eq!(save, reparsed);
    assert_eq!(&upgraded[4..11], b"\x06slv|v2");
}
