// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Consumer-driven contract test against a REAL Ember+ reply.
//!
//! `fixtures/getdir-root-reply.hex` is the bench provider's root GetDirectory
//! reply (PROTOCOL.DEV.EMBER, TREE_LAYOUT_VERSION 1), recorded off the wire
//! with `ember_probe.py --raw` and copied here so this crate's test runs in a
//! standalone clone. The provider's `SRC/test.sh` checks a fresh reply against
//! the same file, so a layout change on either side shows up red.
//!
//! The S101 de-framing below is test scaffolding (this crate reads BER, not
//! S101); the BER walk is the crate's public `read_tlv`.

use apkaudio_ember::tree::{read_tlv, BerTlv, BerValue};

const FIXTURE: &str = include_str!("../fixtures/getdir-root-reply.hex");

fn hex_bytes(text: &str) -> Vec<u8> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .flat_map(|l| l.split_whitespace())
        .map(|b| u8::from_str_radix(b, 16).expect("hex byte"))
        .collect()
}

/// CRC-16/X-25 (reflected 0x1021, init 0xFFFF, final complement) — S101's.
fn crc16(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for b in bytes {
        crc ^= u16::from(*b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0x8408 } else { crc >> 1 };
        }
    }
    !crc
}

/// BoF 0xFE … EoF 0xFF, 0xFD escapes the next byte (XOR 0x20), the last two
/// payload bytes are the CRC low byte first. Returns the checked payload.
fn s101_payload(frame: &[u8]) -> Vec<u8> {
    assert_eq!(frame.first(), Some(&0xFE), "S101 BoF");
    assert_eq!(frame.last(), Some(&0xFF), "S101 EoF");
    let mut out = Vec::new();
    let mut escaped = false;
    for &b in &frame[1..frame.len() - 1] {
        if escaped {
            out.push(b ^ 0x20);
            escaped = false;
        } else if b == 0xFD {
            escaped = true;
        } else {
            out.push(b);
        }
    }
    let (body, crc) = out.split_at(out.len() - 2);
    assert_eq!(crc16(body), u16::from_le_bytes([crc[0], crc[1]]), "S101 CRC-16");
    body.to_vec()
}

/// The EmBER message header: slot, message type 0x0E, command 0x00 (EmBER),
/// version, flags, DTD, app-bytes length, app bytes — then the BER.
fn ember_ber(payload: &[u8]) -> &[u8] {
    assert_eq!(payload[1], 0x0E, "message type EmBER");
    assert_eq!(payload[2], 0x00, "command EmBER");
    assert_eq!(payload[5], 0x01, "DTD Glow");
    let app_len = payload[6] as usize;
    &payload[7 + app_len..]
}

fn kids<'a, 'b>(tlv: &'b BerTlv<'a>) -> &'b [BerTlv<'a>] {
    match &tlv.value {
        BerValue::Constructed(c) => c,
        BerValue::Primitive(_) => panic!("tag {} class {} is primitive", tlv.tag, tlv.class),
    }
}

fn find<'a, 'b>(tlv: &'b BerTlv<'a>, class: u8, tag: u32) -> &'b BerTlv<'a> {
    kids(tlv)
        .iter()
        .find(|k| k.class == class && k.tag == tag)
        .unwrap_or_else(|| panic!("no [{class}:{tag}] under [{}:{}]", tlv.class, tlv.tag))
}

#[test]
fn the_providers_root_getdirectory_reply_names_its_three_nodes_in_order() {
    let payload = s101_payload(&hex_bytes(FIXTURE));
    let (root, rest) = read_tlv(ember_ber(&payload)).expect("the reply is one BER TLV");
    assert!(rest.is_empty(), "{} bytes after the root", rest.len());

    // Glow: Root = [APPLICATION 0], RootElementCollection = [APPLICATION 11],
    // each element [0] → Node [APPLICATION 3] { [0] number, [1] contents SET
    // { [0] identifier UTF8String, … } }.
    assert_eq!((root.class, root.tag), (1, 0), "Glow Root");
    let collection = &kids(&root)[0];
    assert_eq!((collection.class, collection.tag), (1, 11), "RootElementCollection");

    let mut seen = Vec::new();
    for element in kids(collection) {
        assert_eq!((element.class, element.tag), (2, 0), "a collection element");
        let node = &kids(element)[0];
        assert_eq!((node.class, node.tag), (1, 3), "a Node");
        let number = match &find(node, 2, 0).value {
            BerValue::Constructed(c) => match &c[0].value {
                BerValue::Primitive(p) => p.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)),
                _ => panic!("number is not an INTEGER"),
            },
            _ => panic!("number is not explicitly tagged"),
        };
        let set = &kids(find(node, 2, 1))[0];
        let ident = &kids(find(set, 2, 0))[0];
        assert_eq!((ident.class, ident.tag), (0, 12), "UTF8String");
        let BerValue::Primitive(text) = ident.value else { panic!("identifier") };
        seen.push((number, String::from_utf8(text.to_vec()).unwrap()));
    }
    assert_eq!(
        seen,
        vec![
            (1, "Control Surface 1".to_string()),
            (2, "Control Surface 2".to_string()),
            (3, "Control Surface 3".to_string()),
        ]
    );
}
