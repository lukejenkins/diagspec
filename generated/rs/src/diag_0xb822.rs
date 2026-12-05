// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb822.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb822, 0")]
pub struct Diag0xb822 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb822Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb822Body {
    #[deku(id = "3")]
    V03(V03),
    #[deku(id = "0")]
    V00(V00),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb822Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb822Body::V03(v) => crate::rt::Dump::dump(v, o),
            Diag0xb822Body::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0xb822Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb822 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V03 {
    pub version_minor_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_word: u16,
    #[deku(endian = "little")]
    pub mib_word: u16,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V03 {
    pub fn sfn(&self) -> i64 {
        (self.sfn_word as i64) & 1023_i64
    }
    pub fn sfn_reserved_b10_14(&self) -> i64 {
        ((self.sfn_word as i64) >> 10_i64) & 31_i64
    }
    pub fn not_barred_bit(&self) -> i64 {
        (self.sfn_word as i64) >> 15_i64
    }
    pub fn search_space_zero(&self) -> i64 {
        (self.mib_word as i64) & 15_i64
    }
    pub fn coreset_zero(&self) -> i64 {
        ((self.mib_word as i64) >> 4_i64) & 15_i64
    }
    pub fn dmrs_type_a_pos3_bit(&self) -> i64 {
        ((self.mib_word as i64) >> 8_i64) & 1_i64
    }
    pub fn flag_b9(&self) -> i64 {
        ((self.mib_word as i64) >> 9_i64) & 1_i64
    }
    pub fn ssb_subcarrier_offset(&self) -> i64 {
        ((self.mib_word as i64) >> 10_i64) & 15_i64
    }
    pub fn scs_common_bit(&self) -> i64 {
        ((self.mib_word as i64) >> 14_i64) & 1_i64
    }
    pub fn mib_reserved_b15(&self) -> i64 {
        (self.mib_word as i64) >> 15_i64
    }
}

impl crate::rt::Dump for V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_minor_hi\":");
        crate::rt::Dump::dump(&self.version_minor_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"sfn_word\":");
        crate::rt::Dump::dump(&self.sfn_word, o);
        o.push_str(",\"mib_word\":");
        crate::rt::Dump::dump(&self.mib_word, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"sfn_reserved_b10_14\":");
        crate::rt::Dump::dump(&self.sfn_reserved_b10_14(), o);
        o.push_str(",\"not_barred_bit\":");
        crate::rt::Dump::dump(&self.not_barred_bit(), o);
        o.push_str(",\"search_space_zero\":");
        crate::rt::Dump::dump(&self.search_space_zero(), o);
        o.push_str(",\"coreset_zero\":");
        crate::rt::Dump::dump(&self.coreset_zero(), o);
        o.push_str(",\"dmrs_type_a_pos3_bit\":");
        crate::rt::Dump::dump(&self.dmrs_type_a_pos3_bit(), o);
        o.push_str(",\"flag_b9\":");
        crate::rt::Dump::dump(&self.flag_b9(), o);
        o.push_str(",\"ssb_subcarrier_offset\":");
        crate::rt::Dump::dump(&self.ssb_subcarrier_offset(), o);
        o.push_str(",\"scs_common_bit\":");
        crate::rt::Dump::dump(&self.scs_common_bit(), o);
        o.push_str(",\"mib_reserved_b15\":");
        crate::rt::Dump::dump(&self.mib_reserved_b15(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V00 {
    pub version_minor_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_word: u16,
    #[deku(endian = "little")]
    pub mib_word: u16,
    pub unknown_14: u8,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V00 {
    pub fn sfn(&self) -> i64 {
        (self.sfn_word as i64) & 1023_i64
    }
    pub fn sfn_reserved_b10_14(&self) -> i64 {
        ((self.sfn_word as i64) >> 10_i64) & 31_i64
    }
    pub fn not_barred_bit(&self) -> i64 {
        (self.sfn_word as i64) >> 15_i64
    }
    pub fn search_space_zero(&self) -> i64 {
        (self.mib_word as i64) & 15_i64
    }
    pub fn coreset_zero(&self) -> i64 {
        ((self.mib_word as i64) >> 4_i64) & 15_i64
    }
    pub fn dmrs_type_a_pos3_bit(&self) -> i64 {
        ((self.mib_word as i64) >> 8_i64) & 1_i64
    }
    pub fn flag_b9(&self) -> i64 {
        ((self.mib_word as i64) >> 9_i64) & 1_i64
    }
    pub fn ssb_subcarrier_offset(&self) -> i64 {
        ((self.mib_word as i64) >> 10_i64) & 15_i64
    }
    pub fn k_ssb(&self) -> i64 {
        ((self.mib_word as i64) >> 10_i64) & 31_i64
    }
    pub fn scs_common_bit(&self) -> i64 {
        (self.mib_word as i64) >> 15_i64
    }
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_minor_hi\":");
        crate::rt::Dump::dump(&self.version_minor_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"sfn_word\":");
        crate::rt::Dump::dump(&self.sfn_word, o);
        o.push_str(",\"mib_word\":");
        crate::rt::Dump::dump(&self.mib_word, o);
        o.push_str(",\"unknown_14\":");
        crate::rt::Dump::dump(&self.unknown_14, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"sfn_reserved_b10_14\":");
        crate::rt::Dump::dump(&self.sfn_reserved_b10_14(), o);
        o.push_str(",\"not_barred_bit\":");
        crate::rt::Dump::dump(&self.not_barred_bit(), o);
        o.push_str(",\"search_space_zero\":");
        crate::rt::Dump::dump(&self.search_space_zero(), o);
        o.push_str(",\"coreset_zero\":");
        crate::rt::Dump::dump(&self.coreset_zero(), o);
        o.push_str(",\"dmrs_type_a_pos3_bit\":");
        crate::rt::Dump::dump(&self.dmrs_type_a_pos3_bit(), o);
        o.push_str(",\"flag_b9\":");
        crate::rt::Dump::dump(&self.flag_b9(), o);
        o.push_str(",\"ssb_subcarrier_offset\":");
        crate::rt::Dump::dump(&self.ssb_subcarrier_offset(), o);
        o.push_str(",\"k_ssb\":");
        crate::rt::Dump::dump(&self.k_ssb(), o);
        o.push_str(",\"scs_common_bit\":");
        crate::rt::Dump::dump(&self.scs_common_bit(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UnknownVersion {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UnknownVersion {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
