// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb0cd.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0xb0cd {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb0cdBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64", id = "id", endian = "endian")]
pub enum Diag0xb0cdBody {
    #[deku(id = "32")]
    V20(V20),
    #[deku(id = "40")]
    V28(V28),
    #[deku(id = "41")]
    V29(V29),
    #[deku(id_pat = "_")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb0cdBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb0cdBody::V20(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0cdBody::V28(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0cdBody::V29(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0cdBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb0cd {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V20 {
    pub num_combos: u8,
    pub reserved: u8,
    #[deku(count = "usize::try_from(100_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<ComboV20>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboV20 {
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub ccs: Vec<CcV20>,
}

impl crate::rt::Dump for ComboV20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ccs\":");
        crate::rt::Dump::dump(&self.ccs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct CcV20 {
    pub band: u16,
    pub dl_bw_class: u8,
    pub reserved_0x02: u8,
    pub ul_bw_class: u8,
    pub ul_enabled: u8,
}

impl crate::rt::Dump for CcV20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"dl_bw_class\":");
        crate::rt::Dump::dump(&self.dl_bw_class, o);
        o.push_str(",\"reserved_0x02\":");
        crate::rt::Dump::dump(&self.reserved_0x02, o);
        o.push_str(",\"ul_bw_class\":");
        crate::rt::Dump::dump(&self.ul_bw_class, o);
        o.push_str(",\"ul_enabled\":");
        crate::rt::Dump::dump(&self.ul_enabled, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V28 {
    pub num_combos: u8,
    pub reserved: u8,
    #[deku(count = "usize::try_from(100_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<ComboV28>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V28 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboV28 {
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub ccs: Vec<CcV28>,
}

impl crate::rt::Dump for ComboV28 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ccs\":");
        crate::rt::Dump::dump(&self.ccs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct CcV28 {
    pub band: u16,
    pub dl_bw_class: u8,
    pub mimo_dl_idx: u8,
    pub ul_bw_class: u8,
    pub mimo_ul_idx: u8,
    pub cc_ext: u8,
}

impl crate::rt::Dump for CcV28 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"dl_bw_class\":");
        crate::rt::Dump::dump(&self.dl_bw_class, o);
        o.push_str(",\"mimo_dl_idx\":");
        crate::rt::Dump::dump(&self.mimo_dl_idx, o);
        o.push_str(",\"ul_bw_class\":");
        crate::rt::Dump::dump(&self.ul_bw_class, o);
        o.push_str(",\"mimo_ul_idx\":");
        crate::rt::Dump::dump(&self.mimo_ul_idx, o);
        o.push_str(",\"cc_ext\":");
        crate::rt::Dump::dump(&self.cc_ext, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V29 {
    pub num_combos: u8,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<ComboV29>,
    #[deku(count = "usize::try_from(100_i64 - (*num_combos as i64)).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*num_combos as i64) <= 100_i64")]
    pub tail_bytes: Option<Vec<u8>>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V29 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"tail_bytes\":");
        crate::rt::Dump::dump(&self.tail_bytes, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboV29 {
    pub cc_count: u8,
    #[deku(count = "usize::try_from(*cc_count as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub ccs: Vec<CcV29>,
}

impl crate::rt::Dump for ComboV29 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cc_count\":");
        crate::rt::Dump::dump(&self.cc_count, o);
        o.push_str(",\"ccs\":");
        crate::rt::Dump::dump(&self.ccs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct CcV29 {
    pub band: u16,
    pub dl_bw_class: u8,
    pub ul_bw_class: u8,
    pub mimo_dl_idx: u8,
    pub mimo_ul_idx: u8,
    pub modulation: u8,
}

impl crate::rt::Dump for CcV29 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"dl_bw_class\":");
        crate::rt::Dump::dump(&self.dl_bw_class, o);
        o.push_str(",\"ul_bw_class\":");
        crate::rt::Dump::dump(&self.ul_bw_class, o);
        o.push_str(",\"mimo_dl_idx\":");
        crate::rt::Dump::dump(&self.mimo_dl_idx, o);
        o.push_str(",\"mimo_ul_idx\":");
        crate::rt::Dump::dump(&self.mimo_ul_idx, o);
        o.push_str(",\"modulation\":");
        crate::rt::Dump::dump(&self.modulation, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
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
