// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb821.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb821, 0")]
pub struct Diag0xb821 {
    #[deku(endian = "little")]
    pub version: u32,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb821Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb821Body {
    #[deku(id = "9")]
    V9(V9),
    #[deku(id = "12")]
    V12(V12),
    #[deku(id = "14")]
    V14(V14),
    #[deku(id = "17")]
    V17(V17),
    #[deku(id = "19")]
    V19(V19),
    #[deku(id = "23")]
    V23(V23),
    #[deku(id = "26")]
    V26(V26),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb821Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb821Body::V9(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::V12(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::V14(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::V17(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::V19(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::V23(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::V26(v) => crate::rt::Dump::dump(v, o),
            Diag0xb821Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb821 {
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
pub struct V9 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_raw: u32,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V9 {
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn_raw as i64) >> 16_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        ((self.sfn_subfn_raw as i64) >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        ((self.sfn_subfn_raw as i64) & 67108863_i64) != 0_i64
    }
}

impl crate::rt::Dump for V9 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V12 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_lo: u16,
    pub sfn_subfn_hi: u8,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V12 {
    pub fn sfn_subfn_raw(&self) -> i64 {
        (self.sfn_subfn_lo as i64) | ((self.sfn_subfn_hi as i64) << 16_i64)
    }
    pub fn sfn(&self) -> i64 {
        (self.sfn_subfn_raw() >> 9_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.sfn_subfn_raw() >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        (self.sfn_subfn_raw() & 524287_i64) != 0_i64
    }
}

impl crate::rt::Dump for V12 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_lo\":");
        crate::rt::Dump::dump(&self.sfn_subfn_lo, o);
        o.push_str(",\"sfn_subfn_hi\":");
        crate::rt::Dump::dump(&self.sfn_subfn_hi, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V14 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_lo: u16,
    pub sfn_subfn_hi: u8,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V14 {
    pub fn sfn_subfn_raw(&self) -> i64 {
        (self.sfn_subfn_lo as i64) | ((self.sfn_subfn_hi as i64) << 16_i64)
    }
    pub fn sfn(&self) -> i64 {
        (self.sfn_subfn_raw() >> 9_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.sfn_subfn_raw() >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        (self.sfn_subfn_raw() & 524287_i64) != 0_i64
    }
}

impl crate::rt::Dump for V14 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_lo\":");
        crate::rt::Dump::dump(&self.sfn_subfn_lo, o);
        o.push_str(",\"sfn_subfn_hi\":");
        crate::rt::Dump::dump(&self.sfn_subfn_hi, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V17 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub cell_global_id: u64,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_lo: u16,
    pub sfn_subfn_hi: u8,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V17 {
    pub fn sfn_subfn_raw(&self) -> i64 {
        (self.sfn_subfn_lo as i64) | ((self.sfn_subfn_hi as i64) << 16_i64)
    }
    pub fn sfn(&self) -> i64 {
        (self.sfn_subfn_raw() >> 9_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.sfn_subfn_raw() >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        (self.sfn_subfn_raw() & 524287_i64) != 0_i64
    }
}

impl crate::rt::Dump for V17 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"cell_global_id\":");
        crate::rt::Dump::dump(&self.cell_global_id, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_lo\":");
        crate::rt::Dump::dump(&self.sfn_subfn_lo, o);
        o.push_str(",\"sfn_subfn_hi\":");
        crate::rt::Dump::dump(&self.sfn_subfn_hi, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V19 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub cell_global_id: u64,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_lo: u16,
    pub sfn_subfn_hi: u8,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved: Vec<u8>,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V19 {
    pub fn sfn_subfn_raw(&self) -> i64 {
        (self.sfn_subfn_lo as i64) | ((self.sfn_subfn_hi as i64) << 16_i64)
    }
    pub fn sfn(&self) -> i64 {
        (self.sfn_subfn_raw() >> 9_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.sfn_subfn_raw() >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        (self.sfn_subfn_raw() & 524287_i64) != 0_i64
    }
}

impl crate::rt::Dump for V19 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"cell_global_id\":");
        crate::rt::Dump::dump(&self.cell_global_id, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_lo\":");
        crate::rt::Dump::dump(&self.sfn_subfn_lo, o);
        o.push_str(",\"sfn_subfn_hi\":");
        crate::rt::Dump::dump(&self.sfn_subfn_hi, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V23 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub cell_global_id: u64,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_lo: u16,
    pub sfn_subfn_hi: u8,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved: Vec<u8>,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V23 {
    pub fn sfn_subfn_raw(&self) -> i64 {
        (self.sfn_subfn_lo as i64) | ((self.sfn_subfn_hi as i64) << 16_i64)
    }
    pub fn sfn(&self) -> i64 {
        (self.sfn_subfn_raw() >> 9_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.sfn_subfn_raw() >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        (self.sfn_subfn_raw() & 524287_i64) != 0_i64
    }
}

impl crate::rt::Dump for V23 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"cell_global_id\":");
        crate::rt::Dump::dump(&self.cell_global_id, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_lo\":");
        crate::rt::Dump::dump(&self.sfn_subfn_lo, o);
        o.push_str(",\"sfn_subfn_hi\":");
        crate::rt::Dump::dump(&self.sfn_subfn_hi, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V26 {
    pub rrc_release: u8,
    pub rrc_version: u8,
    pub bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub cell_global_id: u64,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn_lo: u16,
    pub sfn_subfn_hi: u8,
    pub pdu_id: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved: Vec<u8>,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V26 {
    pub fn sfn_subfn_raw(&self) -> i64 {
        (self.sfn_subfn_lo as i64) | ((self.sfn_subfn_hi as i64) << 16_i64)
    }
    pub fn sfn(&self) -> i64 {
        (self.sfn_subfn_raw() >> 9_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.sfn_subfn_raw() >> 3_i64) & 15_i64
    }
    pub fn sfn_stamped(&self) -> bool {
        (self.sfn_subfn_raw() & 524287_i64) != 0_i64
    }
}

impl crate::rt::Dump for V26 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_version\":");
        crate::rt::Dump::dump(&self.rrc_version, o);
        o.push_str(",\"bearer_id\":");
        crate::rt::Dump::dump(&self.bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"cell_global_id\":");
        crate::rt::Dump::dump(&self.cell_global_id, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"sfn_subfn_lo\":");
        crate::rt::Dump::dump(&self.sfn_subfn_lo, o);
        o.push_str(",\"sfn_subfn_hi\":");
        crate::rt::Dump::dump(&self.sfn_subfn_hi, o);
        o.push_str(",\"pdu_id\":");
        crate::rt::Dump::dump(&self.pdu_id, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn_subfn_raw\":");
        crate::rt::Dump::dump(&self.sfn_subfn_raw(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn_stamped\":");
        crate::rt::Dump::dump(&self.sfn_stamped(), o);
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
