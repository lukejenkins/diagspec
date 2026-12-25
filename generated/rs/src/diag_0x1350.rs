// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1350.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1350, 0")]
pub struct Diag0x1350 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1350Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1350Body {
    #[deku(id = "5")]
    V05(V05),
    #[deku(id = "6")]
    V06(V06),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1350Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1350Body::V05(v) => crate::rt::Dump::dump(v, o),
            Diag0x1350Body::V06(v) => crate::rt::Dump::dump(v, o),
            Diag0x1350Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1350 {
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
pub struct V05 {
    pub const_0d: u8,
    #[deku(count = "usize::try_from(27_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_pre: Vec<u8>,
    pub entry_count: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_mid: Vec<u8>,
    #[deku(reader = "if (*entry_count as i64) >= 1_i64 { { let n = usize::try_from((*entry_count as i64) - 1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(V05Entry::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }.map(Some) } else { Ok(None) }", writer = "match entries { Some(v) => { for x in v.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }, None => Ok(()) }")]
    pub entries: Option<Vec<V05Entry>>,
    pub last_entry: V05EntryTail,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"const_0d\":");
        crate::rt::Dump::dump(&self.const_0d, o);
        o.push_str(",\"reserved_pre\":");
        crate::rt::Dump::dump(&self.reserved_pre, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"reserved_mid\":");
        crate::rt::Dump::dump(&self.reserved_mid, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"last_entry\":");
        crate::rt::Dump::dump(&self.last_entry, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06 {
    pub record_kind: u8,
    pub byte_2: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_var4: Vec<u8>,
    #[deku(endian = "little")]
    pub sys_time_lo: u32,
    #[deku(endian = "little")]
    pub sys_time_hi: u16,
    pub const_13: u8,
    pub flag14: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_15: Vec<u8>,
    pub hdr_slot: V06Entry,
    #[deku(endian = "little")]
    pub marker_word: u16,
    #[deku(ctx = "((*record_kind as i64) << 16_i64) | (*marker_word as i64)")]
    pub form: V06Form,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V06Form {
    #[deku(id = "459098")]
    V06Hdr(V06Hdr),
    #[deku(id = "393216")]
    V06Mdm9600(V06Mdm9600),
    #[deku(id_pat = "_", writer = "match self { Self::V061x(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    V061x(V061x),
}

impl crate::rt::Dump for V06Form {
    fn dump(&self, o: &mut String) {
        match self {
            V06Form::V06Hdr(v) => crate::rt::Dump::dump(v, o),
            V06Form::V06Mdm9600(v) => crate::rt::Dump::dump(v, o),
            V06Form::V061x(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V06 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"record_kind\":");
        crate::rt::Dump::dump(&self.record_kind, o);
        o.push_str(",\"byte_2\":");
        crate::rt::Dump::dump(&self.byte_2, o);
        o.push_str(",\"hdr_var4\":");
        crate::rt::Dump::dump(&self.hdr_var4, o);
        o.push_str(",\"sys_time_lo\":");
        crate::rt::Dump::dump(&self.sys_time_lo, o);
        o.push_str(",\"sys_time_hi\":");
        crate::rt::Dump::dump(&self.sys_time_hi, o);
        o.push_str(",\"const_13\":");
        crate::rt::Dump::dump(&self.const_13, o);
        o.push_str(",\"flag14\":");
        crate::rt::Dump::dump(&self.flag14, o);
        o.push_str(",\"reserved_15\":");
        crate::rt::Dump::dump(&self.reserved_15, o);
        o.push_str(",\"hdr_slot\":");
        crate::rt::Dump::dump(&self.hdr_slot, o);
        o.push_str(",\"marker_word\":");
        crate::rt::Dump::dump(&self.marker_word, o);
        o.push_str(",\"form\":");
        crate::rt::Dump::dump(&self.form, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V061x {
    pub cfg_b27: u8,
    pub marker_tail: u8,
    pub n_entries: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_30: Vec<u8>,
    #[deku(count = "usize::try_from(*n_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<V06Entry>,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V061x {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cfg_b27\":");
        crate::rt::Dump::dump(&self.cfg_b27, o);
        o.push_str(",\"marker_tail\":");
        crate::rt::Dump::dump(&self.marker_tail, o);
        o.push_str(",\"n_entries\":");
        crate::rt::Dump::dump(&self.n_entries, o);
        o.push_str(",\"reserved_30\":");
        crate::rt::Dump::dump(&self.reserved_30, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06Hdr {
    #[deku(endian = "little")]
    pub temp_mdegc: u16,
    pub n_entries: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_30: Vec<u8>,
    #[deku(count = "usize::try_from(*n_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<V06Entry>,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V06Hdr {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"temp_mdegc\":");
        crate::rt::Dump::dump(&self.temp_mdegc, o);
        o.push_str(",\"n_entries\":");
        crate::rt::Dump::dump(&self.n_entries, o);
        o.push_str(",\"reserved_30\":");
        crate::rt::Dump::dump(&self.reserved_30, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06Mdm9600 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_27: Vec<u8>,
    pub temp_degc: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_30: Vec<u8>,
    pub n_slots: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_34: Vec<u8>,
    #[deku(endian = "little")]
    pub band_class: u16,
    #[deku(endian = "little")]
    pub channel: u16,
    #[deku(endian = "little")]
    pub dl_freq_mhz: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_43: Vec<u8>,
    #[deku(count = "usize::try_from(*n_slots as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<V06Mdm9600Slot>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V06Mdm9600 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_27\":");
        crate::rt::Dump::dump(&self.reserved_27, o);
        o.push_str(",\"temp_degc\":");
        crate::rt::Dump::dump(&self.temp_degc, o);
        o.push_str(",\"reserved_30\":");
        crate::rt::Dump::dump(&self.reserved_30, o);
        o.push_str(",\"n_slots\":");
        crate::rt::Dump::dump(&self.n_slots, o);
        o.push_str(",\"reserved_34\":");
        crate::rt::Dump::dump(&self.reserved_34, o);
        o.push_str(",\"band_class\":");
        crate::rt::Dump::dump(&self.band_class, o);
        o.push_str(",\"channel\":");
        crate::rt::Dump::dump(&self.channel, o);
        o.push_str(",\"dl_freq_mhz\":");
        crate::rt::Dump::dump(&self.dl_freq_mhz, o);
        o.push_str(",\"reserved_43\":");
        crate::rt::Dump::dump(&self.reserved_43, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06Mdm9600Slot {
    #[deku(endian = "little")]
    pub vco: u16,
    #[deku(endian = "little")]
    pub w1: i16,
    #[deku(endian = "little")]
    pub w2: i16,
    #[deku(endian = "little")]
    pub rot_q2: i16,
}

impl crate::rt::Dump for V06Mdm9600Slot {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"vco\":");
        crate::rt::Dump::dump(&self.vco, o);
        o.push_str(",\"w1\":");
        crate::rt::Dump::dump(&self.w1, o);
        o.push_str(",\"w2\":");
        crate::rt::Dump::dump(&self.w2, o);
        o.push_str(",\"rot_q2\":");
        crate::rt::Dump::dump(&self.rot_q2, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V05Entry {
    #[deku(endian = "little")]
    pub val_a: i16,
    #[deku(endian = "little")]
    pub val_b: i16,
    #[deku(endian = "little")]
    pub val_c: i16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pad: Vec<u8>,
}

impl crate::rt::Dump for V05Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"val_a\":");
        crate::rt::Dump::dump(&self.val_a, o);
        o.push_str(",\"val_b\":");
        crate::rt::Dump::dump(&self.val_b, o);
        o.push_str(",\"val_c\":");
        crate::rt::Dump::dump(&self.val_c, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V05EntryTail {
    #[deku(endian = "little")]
    pub val_a: i16,
    #[deku(endian = "little")]
    pub val_b: i16,
    #[deku(endian = "little")]
    pub val_c: i16,
}

impl crate::rt::Dump for V05EntryTail {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"val_a\":");
        crate::rt::Dump::dump(&self.val_a, o);
        o.push_str(",\"val_b\":");
        crate::rt::Dump::dump(&self.val_b, o);
        o.push_str(",\"val_c\":");
        crate::rt::Dump::dump(&self.val_c, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06Entry {
    #[deku(endian = "little")]
    pub w0: i16,
    #[deku(endian = "little")]
    pub w1: i16,
    #[deku(endian = "little")]
    pub w2: i16,
    #[deku(endian = "little")]
    pub w3: i16,
}

impl crate::rt::Dump for V06Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"w0\":");
        crate::rt::Dump::dump(&self.w0, o);
        o.push_str(",\"w1\":");
        crate::rt::Dump::dump(&self.w1, o);
        o.push_str(",\"w2\":");
        crate::rt::Dump::dump(&self.w2, o);
        o.push_str(",\"w3\":");
        crate::rt::Dump::dump(&self.w3, o);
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
