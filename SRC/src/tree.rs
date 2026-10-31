// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The BER walker: plain Rust over `nom`, no interpreter.
//!
//! Pure BER (X.690) — tag, length, value; constructed values recurse. The
//! Python adapter that hands a parsed tree to an interpreter is `crate::py`
//! (feature `python`), split out of this file on 2026-10-30 so the domain
//! module carries no PyO3.
//!
//! No Ember+ (Glow) node model above the raw TLV yet, deliberately: it lands
//! with the first consumer, written against what that consumer reads (see
//! PRINCIPLES "write the reader first").

use nom::{
    IResult,
    bytes::complete::take,
    number::complete::u8,
    error::Error,
};

/// One BER TLV: the header read off the wire, and its value borrowed from
/// the input. Public so a BER reader elsewhere (PLUGIN.TRENDNET's `read_tlv`,
/// the `PROTOCOL.DEV.EMBER` probe) can adopt this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BerTlv<'a> {
    /// The tag number (high-tag-number form folded in).
    pub tag: u32,
    pub is_constructed: bool,
    /// 0 universal, 1 application, 2 context-specific, 3 private.
    pub class: u8,
    pub value: BerValue<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BerValue<'a> {
    Primitive(&'a [u8]),
    Constructed(Vec<BerTlv<'a>>),
}

/// Why bytes are not one BER TLV this walker reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BerError(pub String);

impl std::fmt::Display for BerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BER: {}", self.0)
    }
}

impl std::error::Error for BerError {}

/// Read one TLV off the front of `bytes`: the TLV and the bytes after it.
///
/// The crate's public door; `nom` stays behind it. Refuses an indefinite
/// length and a value shorter than its length says.
pub fn read_tlv(bytes: &[u8]) -> Result<(BerTlv<'_>, &[u8]), BerError> {
    parse_ber_tlv(bytes)
        .map(|(rest, tlv)| (tlv, rest))
        .map_err(|e| BerError(match e {
            nom::Err::Incomplete(_) => "truncated".to_string(),
            nom::Err::Error(e) | nom::Err::Failure(e) => format!("{:?} at {} bytes from the end", e.code, e.input.len()),
        }))
}

/// The identifier octets: class, constructed bit, tag number.
fn parse_tag(input: &[u8]) -> IResult<&[u8], (u32, bool, u8)> {
    let (input, first_byte) = u8(input)?;
    let class = (first_byte & 0xC0) >> 6;
    let is_constructed = (first_byte & 0x20) != 0;
    let mut tag = (first_byte & 0x1F) as u32;

    if tag == 0x1F {
        // High-tag-number form
        let mut input = input;
        tag = 0;
        loop {
            let (next_input, byte) = u8(input)?;
            input = next_input;
            tag = (tag << 7) | (byte & 0x7F) as u32;
            if (byte & 0x80) == 0 {
                break;
            }
        }
        Ok((input, (tag, is_constructed, class)))
    } else {
        Ok((input, (tag, is_constructed, class)))
    }
}

/// The length octets: short or long form; indefinite (`0x80`) is refused.
fn parse_length(input: &[u8]) -> IResult<&[u8], usize> {
    let (input, first_byte) = u8(input)?;
    if first_byte == 0x80 {
        // Indefinite length - not fully supported here for simplicity
        return Err(nom::Err::Error(Error::new(input, nom::error::ErrorKind::Tag)));
    }
    
    if (first_byte & 0x80) == 0 {
        // Short form
        Ok((input, first_byte as usize))
    } else {
        // Long form
        let n_bytes = (first_byte & 0x7F) as usize;
        let (input, length_bytes) = take(n_bytes)(input)?;
        let mut length = 0usize;
        for &b in length_bytes {
            length = (length << 8) | (b as usize);
        }
        Ok((input, length))
    }
}

/// One TLV off the front of `input`; the remainder is handed back.
pub(crate) fn parse_ber_tlv(input: &[u8]) -> IResult<&[u8], BerTlv<'_>> {
    let (input, (tag, is_constructed, class)) = parse_tag(input)?;
    let (input, length) = parse_length(input)?;
    let (input, value_bytes) = take(length)(input)?;

    if is_constructed {
        let mut children = Vec::new();
        let mut remaining = value_bytes;
        while !remaining.is_empty() {
            let (next_remaining, child) = parse_ber_tlv(remaining)?;
            remaining = next_remaining;
            children.push(child);
        }
        Ok((input, BerTlv {
            tag,
            is_constructed,
            class,
            value: BerValue::Constructed(children),
        }))
    } else {
        Ok((input, BerTlv {
            tag,
            is_constructed,
            class,
            value: BerValue::Primitive(value_bytes),
        }))
    }
}

#[cfg(test)]
mod tests {
    //! The first tests this crate has ever had. They PIN what this BER reader
    //! does rather than certify it against a Lawo device, and two of them pin
    //! a limit rather than a behaviour: an indefinite length is refused, and
    //! everything after the first top-level TLV is dropped. Both are states
    //! this crate is in today, written down so that changing either arrives
    //! here as a red test instead of as silence.

    use super::*;

    fn primitive(tlv: &BerTlv<'_>) -> Vec<u8> {
        match &tlv.value {
            BerValue::Primitive(bytes) => bytes.to_vec(),
            BerValue::Constructed(_) => panic!("expected a primitive, got a constructed TLV"),
        }
    }

    fn children<'a, 'b>(tlv: &'b BerTlv<'a>) -> &'b [BerTlv<'a>] {
        match &tlv.value {
            BerValue::Constructed(kids) => kids,
            BerValue::Primitive(_) => panic!("expected a constructed TLV, got a primitive"),
        }
    }

    #[test]
    fn a_primitive_tlv_gives_up_its_tag_class_and_bytes() {
        // 02 01 2A -- universal, primitive, tag 2 (INTEGER), one byte of value.
        let (rest, tlv) = parse_ber_tlv(&[0x02, 0x01, 0x2A]).expect("a well-formed TLV parses");

        assert!(rest.is_empty(), "the whole TLV is consumed");
        assert_eq!(tlv.tag, 2);
        assert_eq!(tlv.class, 0);
        assert!(!tlv.is_constructed);
        assert_eq!(primitive(&tlv), vec![0x2A]);
    }

    #[test]
    fn a_constructed_tlv_holds_its_children_in_the_order_they_arrived() {
        // 30 06 (SEQUENCE) { 02 01 01, 02 01 02 }
        let frame = [0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x02];
        let (rest, tlv) = parse_ber_tlv(&frame).unwrap();

        assert!(rest.is_empty());
        assert!(tlv.is_constructed);
        assert_eq!(tlv.tag, 0x10);
        let kids = children(&tlv);
        assert_eq!(kids.len(), 2);
        assert_eq!(primitive(&kids[0]), vec![0x01]);
        assert_eq!(primitive(&kids[1]), vec![0x02]);
    }

    #[test]
    fn the_high_tag_number_form_is_read_across_its_continuation_bytes() {
        // 5F 81 00 -- application class, low bits 0x1F, so the tag is the
        // 7-bit groups that follow: 0x81 continues, 0x00 ends -> 128. Ember+
        // addresses its glow types in the application class, so this branch is
        // the one a real tree actually takes.
        let (rest, tlv) = parse_ber_tlv(&[0x5F, 0x81, 0x00, 0x01, 0xFF]).unwrap();

        assert!(rest.is_empty());
        assert_eq!(tlv.tag, 128);
        assert_eq!(tlv.class, 1, "application class");
        assert!(!tlv.is_constructed);
        assert_eq!(primitive(&tlv), vec![0xFF]);
    }

    #[test]
    fn the_long_form_length_reads_its_bytes_big_endian() {
        assert_eq!(parse_length(&[0x02]).unwrap().1, 2, "short form is the byte itself");

        // 82 01 00 -> two length bytes, 0x0100 = 256.
        let body = vec![0xAB; 256];
        let mut frame = vec![0x04, 0x82, 0x01, 0x00];
        frame.extend_from_slice(&body);
        let (rest, tlv) = parse_ber_tlv(&frame).unwrap();

        assert!(rest.is_empty());
        assert_eq!(primitive(&tlv).len(), 256);
    }

    #[test]
    fn an_indefinite_length_is_refused_and_that_is_a_limit_not_a_decision() {
        // 0x80 is BER's indefinite length, terminated by an end-of-contents
        // octet pair. This reader rejects it outright -- `parse_length` says
        // "not fully supported here for simplicity" -- so a device that streams
        // its tree with indefinite lengths parses as nothing at all rather than
        // as a partial tree. Nothing has ever put a Lawo frame through this.
        assert!(parse_length(&[0x80, 0x02, 0x01, 0x01, 0x00, 0x00]).is_err());
        assert!(parse_ber_tlv(&[0x30, 0x80, 0x02, 0x01, 0x01, 0x00, 0x00]).is_err());
    }

    #[test]
    fn a_truncated_value_is_an_error_and_not_a_short_read() {
        // The length says four bytes and two arrived. A reader that returned
        // what fitted would hand a half-read parameter upward as though it
        // were whole.
        assert!(parse_ber_tlv(&[0x04, 0x04, 0xAA, 0xBB]).is_err());
        assert!(parse_ber_tlv(&[0x04]).is_err(), "a tag with no length");
        assert!(parse_ber_tlv(&[]).is_err(), "nothing at all");
    }

    #[test]
    fn the_public_door_agrees_with_the_walker_and_hides_nom() {
        let (tlv, rest) = read_tlv(&[0x02, 0x01, 0x2A, 0xFF]).unwrap();
        assert_eq!((tlv.tag, tlv.class, tlv.is_constructed), (2, 0, false));
        assert_eq!(tlv.value, BerValue::Primitive(&[0x2A]));
        assert_eq!(rest, &[0xFF]);
        assert!(read_tlv(&[0x04, 0x04, 0xAA]).is_err());
        assert!(read_tlv(&[0x30, 0x80, 0x00, 0x00]).is_err(), "indefinite length");
    }

    #[test]
    fn everything_after_the_first_top_level_tlv_is_dropped() {
        // `parse_ber_tlv` hands the remainder back, and it is real: two TLVs in
        // one payload leave the second unread here.
        let frame = [0x02, 0x01, 0x01, 0x02, 0x01, 0x02];
        let (rest, first) = parse_ber_tlv(&frame).unwrap();

        assert_eq!(primitive(&first), vec![0x01]);
        assert_eq!(rest, &[0x02, 0x01, 0x02]);

        // And `EmberParser::parse_ber_payload` (crate::py) discards that remainder -- it
        // matches `Ok((_, tlv))`. So a payload carrying two root TLVs reaches
        // Python as one. Ember+ frames a tree as a single root, so this holds
        // today; it is written down because nothing else says it.
    }
}

/// Read one BER TLV, for `crate::self_test`.
///
/// A door that asserts the walker's answer, so the self test checks rather
/// than merely calls it.
pub(crate) fn self_test_tlv(bytes: &[u8]) -> Result<(), String> {
    match parse_ber_tlv(bytes) {
        Ok((rest, tlv)) => {
            if !rest.is_empty() {
                return Err(format!("{} trailing bytes after one TLV", rest.len()));
            }
            match tlv.value {
                BerValue::Primitive(value) if !value.is_empty() => Ok(()),
                BerValue::Primitive(_) => Err("the TLV carried no value".to_string()),
                BerValue::Constructed(_) => {
                    Err("a primitive tag was read as constructed".to_string())
                }
            }
        }
        Err(e) => Err(format!("{e:?}")),
    }
}
