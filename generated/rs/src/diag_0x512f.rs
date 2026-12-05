// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x512f.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x512f, 0")]
pub struct Diag0x512f {
    pub channel: u8,
    pub rr_message_type: u8,
    pub l3_length: u8,
    #[deku(reader = "crate::rt::read_sized(deku::reader, usize::try_from(*l3_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, (if (*l3_length as i64) >= 3_i64 { *channel as i64 } else { 0_i64 }, *l3_length as i64 as u8))", writer = "crate::rt::write_sized(deku::writer, usize::try_from(*l3_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, l3, (if (*l3_length as i64) >= 3_i64 { *channel as i64 } else { 0_i64 }, *l3_length as i64 as u8))")]
    pub l3: Diag0x512fL3,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u8", id = "id")]
pub enum Diag0x512fL3 {
    #[deku(id = "129")]
    L3BlockId81(#[deku(ctx = "arg0")] L3Block),
    #[deku(id = "131")]
    L3BlockId83(#[deku(ctx = "arg0")] L3Block),
    #[deku(id_pat = "_", writer = "match self { Self::UndecodedL3(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UndecodedL3(UndecodedL3),
}

impl crate::rt::Dump for Diag0x512fL3 {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x512fL3::L3BlockId81(v) => crate::rt::Dump::dump(v, o),
            Diag0x512fL3::L3BlockId83(v) => crate::rt::Dump::dump(v, o),
            Diag0x512fL3::UndecodedL3(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x512f {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"channel\":");
        crate::rt::Dump::dump(&self.channel, o);
        o.push_str(",\"rr_message_type\":");
        crate::rt::Dump::dump(&self.rr_message_type, o);
        o.push_str(",\"l3_length\":");
        crate::rt::Dump::dump(&self.l3_length, o);
        o.push_str(",\"l3\":");
        crate::rt::Dump::dump(&self.l3, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "l3_length: u8")]
pub struct L3Block {
    #[deku(skip, default = "l3_length")]
    pub l3_length: u8,
    #[deku(bits = 6)]
    pub l2_pseudo_length: u8,
    #[deku(bits = 2)]
    pub pseudo_length_tag: u8,
    #[deku(bits = 4)]
    pub skip_indicator: u8,
    #[deku(bits = 4)]
    pub protocol_discriminator: u8,
    pub message_type: u8,
    #[deku(ctx = "if !(((*pseudo_length_tag as i64) == 1_i64) && ((*protocol_discriminator as i64) == 6_i64)) { 256_i64 } else { if (((*message_type as i64) == 27_i64) && ((*l3_length as i64) >= 19_i64)) || (((*message_type as i64) == 28_i64) && ((*l3_length as i64) >= 13_i64)) { *message_type as i64 } else { 0_i64 } }")]
    pub body: L3BlockBody,
}

impl L3Block {
    pub fn is_rr(&self) -> bool {
        ((self.pseudo_length_tag as i64) == 1_i64) && ((self.protocol_discriminator as i64) == 6_i64)
    }
    pub fn body_kind(&self) -> i64 {
        if !self.is_rr() { 256_i64 } else { if (((self.message_type as i64) == 27_i64) && ((self.l3_length as i64) >= 19_i64)) || (((self.message_type as i64) == 28_i64) && ((self.l3_length as i64) >= 13_i64)) { self.message_type as i64 } else { 0_i64 } }
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum L3BlockBody {
    #[deku(id = "27")]
    Si3(Si3),
    #[deku(id = "28")]
    Si4(Si4),
    #[deku(id = "256")]
    NotRr(NotRr),
    #[deku(id_pat = "_", writer = "match self { Self::RrOther(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    RrOther(RrOther),
}

impl crate::rt::Dump for L3BlockBody {
    fn dump(&self, o: &mut String) {
        match self {
            L3BlockBody::Si3(v) => crate::rt::Dump::dump(v, o),
            L3BlockBody::Si4(v) => crate::rt::Dump::dump(v, o),
            L3BlockBody::NotRr(v) => crate::rt::Dump::dump(v, o),
            L3BlockBody::RrOther(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for L3Block {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"l2_pseudo_length\":");
        crate::rt::Dump::dump(&self.l2_pseudo_length, o);
        o.push_str(",\"pseudo_length_tag\":");
        crate::rt::Dump::dump(&self.pseudo_length_tag, o);
        o.push_str(",\"skip_indicator\":");
        crate::rt::Dump::dump(&self.skip_indicator, o);
        o.push_str(",\"protocol_discriminator\":");
        crate::rt::Dump::dump(&self.protocol_discriminator, o);
        o.push_str(",\"message_type\":");
        crate::rt::Dump::dump(&self.message_type, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push_str(",\"is_rr\":");
        crate::rt::Dump::dump(&self.is_rr(), o);
        o.push_str(",\"body_kind\":");
        crate::rt::Dump::dump(&self.body_kind(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Si3 {
    #[deku(endian = "big")]
    pub cell_identity: u16,
    #[deku(bits = 4)]
    pub mcc_digit2: u8,
    #[deku(bits = 4)]
    pub mcc_digit1: u8,
    #[deku(bits = 4)]
    pub mnc_digit3: u8,
    #[deku(bits = 4)]
    pub mcc_digit3: u8,
    #[deku(bits = 4)]
    pub mnc_digit2: u8,
    #[deku(bits = 4)]
    pub mnc_digit1: u8,
    #[deku(endian = "big")]
    pub lac: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub control_channel_description: Vec<u8>,
    pub cell_options: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cell_selection: Vec<u8>,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub rach_control: Vec<u8>,
    #[deku(read_all)]
    pub rest_octets: Vec<u8>,
}

impl crate::rt::Dump for Si3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cell_identity\":");
        crate::rt::Dump::dump(&self.cell_identity, o);
        o.push_str(",\"mcc_digit2\":");
        crate::rt::Dump::dump(&self.mcc_digit2, o);
        o.push_str(",\"mcc_digit1\":");
        crate::rt::Dump::dump(&self.mcc_digit1, o);
        o.push_str(",\"mnc_digit3\":");
        crate::rt::Dump::dump(&self.mnc_digit3, o);
        o.push_str(",\"mcc_digit3\":");
        crate::rt::Dump::dump(&self.mcc_digit3, o);
        o.push_str(",\"mnc_digit2\":");
        crate::rt::Dump::dump(&self.mnc_digit2, o);
        o.push_str(",\"mnc_digit1\":");
        crate::rt::Dump::dump(&self.mnc_digit1, o);
        o.push_str(",\"lac\":");
        crate::rt::Dump::dump(&self.lac, o);
        o.push_str(",\"control_channel_description\":");
        crate::rt::Dump::dump(&self.control_channel_description, o);
        o.push_str(",\"cell_options\":");
        crate::rt::Dump::dump(&self.cell_options, o);
        o.push_str(",\"cell_selection\":");
        crate::rt::Dump::dump(&self.cell_selection, o);
        o.push_str(",\"rach_control\":");
        crate::rt::Dump::dump(&self.rach_control, o);
        o.push_str(",\"rest_octets\":");
        crate::rt::Dump::dump(&self.rest_octets, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Si4 {
    #[deku(bits = 4)]
    pub mcc_digit2: u8,
    #[deku(bits = 4)]
    pub mcc_digit1: u8,
    #[deku(bits = 4)]
    pub mnc_digit3: u8,
    #[deku(bits = 4)]
    pub mcc_digit3: u8,
    #[deku(bits = 4)]
    pub mnc_digit2: u8,
    #[deku(bits = 4)]
    pub mnc_digit1: u8,
    #[deku(endian = "big")]
    pub lac: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cell_selection: Vec<u8>,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub rach_control: Vec<u8>,
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for Si4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"mcc_digit2\":");
        crate::rt::Dump::dump(&self.mcc_digit2, o);
        o.push_str(",\"mcc_digit1\":");
        crate::rt::Dump::dump(&self.mcc_digit1, o);
        o.push_str(",\"mnc_digit3\":");
        crate::rt::Dump::dump(&self.mnc_digit3, o);
        o.push_str(",\"mcc_digit3\":");
        crate::rt::Dump::dump(&self.mcc_digit3, o);
        o.push_str(",\"mnc_digit2\":");
        crate::rt::Dump::dump(&self.mnc_digit2, o);
        o.push_str(",\"mnc_digit1\":");
        crate::rt::Dump::dump(&self.mnc_digit1, o);
        o.push_str(",\"lac\":");
        crate::rt::Dump::dump(&self.lac, o);
        o.push_str(",\"cell_selection\":");
        crate::rt::Dump::dump(&self.cell_selection, o);
        o.push_str(",\"rach_control\":");
        crate::rt::Dump::dump(&self.rach_control, o);
        o.push_str(",\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct NotRr {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for NotRr {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RrOther {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for RrOther {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UndecodedL3 {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UndecodedL3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
