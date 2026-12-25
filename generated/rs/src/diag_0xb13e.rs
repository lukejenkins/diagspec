// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb13e.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb13e, 0")]
pub struct Diag0xb13e {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb13eBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb13eBody {
    #[deku(id = "107")]
    V6b(V6b),
    #[deku(id = "122")]
    V7a(V7a),
    #[deku(id = "142")]
    V8e(V8e),
    #[deku(id = "162")]
    VaIda2(Va),
    #[deku(id = "163")]
    VaIda3(Va),
    #[deku(id = "164")]
    VaIda4(Va),
    #[deku(id = "169")]
    VaIda9(Va),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb13eBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb13eBody::V6b(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::V7a(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::V8e(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::VaIda2(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::VaIda3(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::VaIda4(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::VaIda9(v) => crate::rt::Dump::dump(v, o),
            Diag0xb13eBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb13e {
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
pub struct V6b {
    #[deku(bits = 4)]
    pub num_entries: u8,
    #[deku(bits = 4)]
    pub carrier_idx: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(count = "usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<EntryV6b>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V6b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V7a {
    #[deku(bits = 4)]
    pub num_entries: u8,
    #[deku(bits = 4)]
    pub carrier_idx: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(count = "usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<EntryV7a>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V7a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V8e {
    #[deku(bits = 4)]
    pub num_entries: u8,
    #[deku(bits = 4)]
    pub carrier_idx: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(count = "usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<EntryV8e>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V8e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Va {
    #[deku(bits = 4)]
    pub num_entries: u8,
    #[deku(bits = 4)]
    pub carrier_idx: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(count = "usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<EntryVa>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Va {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EntryV6b {
    #[deku(endian = "little")]
    pub sf_word: u16,
    #[deku(endian = "little")]
    pub word2: u16,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub word8: u32,
    #[deku(endian = "little")]
    pub ts_ref: u32,
    #[deku(endian = "little", count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
}

impl crate::rt::Dump for EntryV6b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sf_word\":");
        crate::rt::Dump::dump(&self.sf_word, o);
        o.push_str(",\"word2\":");
        crate::rt::Dump::dump(&self.word2, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"ts_ref\":");
        crate::rt::Dump::dump(&self.ts_ref, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EntryV7a {
    #[deku(endian = "little")]
    pub sf_word: u16,
    #[deku(endian = "little")]
    pub word2: u16,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little", count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
}

impl crate::rt::Dump for EntryV7a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sf_word\":");
        crate::rt::Dump::dump(&self.sf_word, o);
        o.push_str(",\"word2\":");
        crate::rt::Dump::dump(&self.word2, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EntryV8e {
    #[deku(endian = "little")]
    pub sf_word: u16,
    #[deku(endian = "little")]
    pub word2: u16,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub word8: u32,
    #[deku(endian = "little")]
    pub ts_ref: u32,
    #[deku(endian = "little", count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
}

impl crate::rt::Dump for EntryV8e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sf_word\":");
        crate::rt::Dump::dump(&self.sf_word, o);
        o.push_str(",\"word2\":");
        crate::rt::Dump::dump(&self.word2, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"ts_ref\":");
        crate::rt::Dump::dump(&self.ts_ref, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EntryVa {
    #[deku(endian = "little")]
    pub sf_word: u16,
    #[deku(endian = "little")]
    pub word2: u16,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub ts_ref: u32,
    #[deku(endian = "little", count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
}

impl crate::rt::Dump for EntryVa {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sf_word\":");
        crate::rt::Dump::dump(&self.sf_word, o);
        o.push_str(",\"word2\":");
        crate::rt::Dump::dump(&self.word2, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"ts_ref\":");
        crate::rt::Dump::dump(&self.ts_ref, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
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
