// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x713a.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0x713a {
    pub is_uplink: u8,
    pub length_lo: u16,
    pub length_hi: u16,
    #[deku(ctx = "*length_hi as i64, *length_lo as i64 as u16")]
    pub body: Diag0x713aBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64, arg0: u16", id = "id", endian = "endian")]
pub enum Diag0x713aBody {
    #[deku(id = "0")]
    Pdu(#[deku(ctx = "arg0")] Pdu),
    #[deku(id_pat = "_")]
    Oversize(Oversize),
}

impl crate::rt::Dump for Diag0x713aBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x713aBody::Pdu(v) => crate::rt::Dump::dump(v, o),
            Diag0x713aBody::Oversize(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x713a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"is_uplink\":");
        crate::rt::Dump::dump(&self.is_uplink, o);
        o.push_str(",\"length_lo\":");
        crate::rt::Dump::dump(&self.length_lo, o);
        o.push_str(",\"length_hi\":");
        crate::rt::Dump::dump(&self.length_hi, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, length: u16", endian = "endian")]
pub struct Pdu {
    #[deku(skip, default = "length")]
    pub length: u16,
    #[deku(count = "usize::try_from(*length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Pdu {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"msg\":");
        crate::rt::Dump::dump(&self.msg, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Oversize {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for Oversize {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
