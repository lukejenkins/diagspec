// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb0c0.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb0c0, 0")]
pub struct Diag0xb0c0 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb0c0Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb0c0Body {
    #[deku(id = "20")]
    V20(V20),
    #[deku(id = "1")]
    NarrowId1(Narrow),
    #[deku(id = "2")]
    NarrowId2(Narrow),
    #[deku(id = "6")]
    NarrowRbId6(NarrowRb),
    #[deku(id = "7")]
    NarrowRbId7(NarrowRb),
    #[deku(id = "9")]
    WideId9(Wide),
    #[deku(id = "12")]
    WideIdc(Wide),
    #[deku(id = "13")]
    WideIdd(Wide),
    #[deku(id = "14")]
    WideIde(Wide),
    #[deku(id = "15")]
    WideIdf(Wide),
    #[deku(id = "24")]
    WideRb(WideRb),
    #[deku(id = "26")]
    BearerId1a(Bearer),
    #[deku(id = "27")]
    BearerId1b(Bearer),
    #[deku(id = "30")]
    BearerPad(BearerPad),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb0c0Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb0c0Body::V20(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::NarrowId1(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::NarrowId2(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::NarrowRbId6(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::NarrowRbId7(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::WideId9(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::WideIdc(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::WideIdd(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::WideIde(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::WideIdf(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::WideRb(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::BearerId1a(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::BearerId1b(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::BearerPad(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0c0Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb0c0 {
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
pub struct V20 {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V20 {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for V20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Narrow {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl Narrow {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for Narrow {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct NarrowRb {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl NarrowRb {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for NarrowRb {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Wide {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl Wide {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for Wide {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct WideRb {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl WideRb {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for WideRb {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Bearer {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub nr_rrc_release: u8,
    pub nr_rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl Bearer {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn nr_rrc_ver_major(&self) -> i64 {
        (self.nr_rrc_ver as i64) >> 4_i64
    }
    pub fn nr_rrc_ver_minor(&self) -> i64 {
        (self.nr_rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for Bearer {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"nr_rrc_release\":");
        crate::rt::Dump::dump(&self.nr_rrc_release, o);
        o.push_str(",\"nr_rrc_ver\":");
        crate::rt::Dump::dump(&self.nr_rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"nr_rrc_ver_major\":");
        crate::rt::Dump::dump(&self.nr_rrc_ver_major(), o);
        o.push_str(",\"nr_rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.nr_rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct BearerPad {
    pub rrc_release: u8,
    pub rrc_ver: u8,
    pub nr_rrc_release: u8,
    pub nr_rrc_ver: u8,
    pub radio_bearer_id: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub sfn_subfn: u16,
    pub channel_type: u8,
    #[deku(endian = "little")]
    pub sib_mask: u32,
    #[deku(endian = "little")]
    pub msg_length: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pad: Vec<u8>,
    #[deku(count = "usize::try_from(*msg_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_data: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl BearerPad {
    pub fn rrc_ver_major(&self) -> i64 {
        (self.rrc_ver as i64) >> 4_i64
    }
    pub fn rrc_ver_minor(&self) -> i64 {
        (self.rrc_ver as i64) & 15_i64
    }
    pub fn nr_rrc_ver_major(&self) -> i64 {
        (self.nr_rrc_ver as i64) >> 4_i64
    }
    pub fn nr_rrc_ver_minor(&self) -> i64 {
        (self.nr_rrc_ver as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.sfn_subfn as i64) >> 4_i64) & 1023_i64
    }
    pub fn subfn(&self) -> i64 {
        (self.sfn_subfn as i64) & 15_i64
    }
}

impl crate::rt::Dump for BearerPad {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_release\":");
        crate::rt::Dump::dump(&self.rrc_release, o);
        o.push_str(",\"rrc_ver\":");
        crate::rt::Dump::dump(&self.rrc_ver, o);
        o.push_str(",\"nr_rrc_release\":");
        crate::rt::Dump::dump(&self.nr_rrc_release, o);
        o.push_str(",\"nr_rrc_ver\":");
        crate::rt::Dump::dump(&self.nr_rrc_ver, o);
        o.push_str(",\"radio_bearer_id\":");
        crate::rt::Dump::dump(&self.radio_bearer_id, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"sfn_subfn\":");
        crate::rt::Dump::dump(&self.sfn_subfn, o);
        o.push_str(",\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"sib_mask\":");
        crate::rt::Dump::dump(&self.sib_mask, o);
        o.push_str(",\"msg_length\":");
        crate::rt::Dump::dump(&self.msg_length, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push_str(",\"msg_data\":");
        crate::rt::Dump::dump(&self.msg_data, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major(), o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor(), o);
        o.push_str(",\"nr_rrc_ver_major\":");
        crate::rt::Dump::dump(&self.nr_rrc_ver_major(), o);
        o.push_str(",\"nr_rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.nr_rrc_ver_minor(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subfn\":");
        crate::rt::Dump::dump(&self.subfn(), o);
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
