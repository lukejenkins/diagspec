// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb315.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb315, 0")]
pub struct Diag0xb315 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb315Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb315Body {
    #[deku(id = "182")]
    EventRecordIdb6(EventRecord),
    #[deku(id = "183")]
    EventRecordIdb7(EventRecord),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb315Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb315Body::EventRecordIdb6(v) => crate::rt::Dump::dump(v, o),
            Diag0xb315Body::EventRecordIdb7(v) => crate::rt::Dump::dump(v, o),
            Diag0xb315Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb315 {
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
pub struct EventRecord {
    #[deku(endian = "little")]
    pub hdr_word: u16,
    pub category: u8,
    #[deku(endian = "little")]
    pub start_lo: u16,
    pub start_hi: u8,
    pub start_pad: u8,
    #[deku(endian = "little")]
    pub end_lo: u16,
    pub end_hi: u8,
    pub end_pad: u8,
    #[deku(endian = "little")]
    pub duration_raw: u32,
    #[deku(endian = "little")]
    pub event_type: u32,
    #[deku(ctx = "*category as i64")]
    pub detail: EventRecordDetail,
}

impl EventRecord {
    pub fn hdr_tag(&self) -> i64 {
        (self.hdr_word as i64) & 3_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.hdr_word as i64) >> 2_i64) & 511_i64
    }
    pub fn slot(&self) -> i64 {
        (self.hdr_word as i64) >> 11_i64
    }
    pub fn start_ustmr(&self) -> i64 {
        (self.start_lo as i64) | ((self.start_hi as i64) << 16_i64)
    }
    pub fn end_ustmr(&self) -> i64 {
        (self.end_lo as i64) | ((self.end_hi as i64) << 16_i64)
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum EventRecordDetail {
    #[deku(id = "3")]
    CondSleep(CondSleep),
    #[deku(id_pat = "_", writer = "match self { Self::EventDetail(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    EventDetail(EventDetail),
}

impl crate::rt::Dump for EventRecordDetail {
    fn dump(&self, o: &mut String) {
        match self {
            EventRecordDetail::CondSleep(v) => crate::rt::Dump::dump(v, o),
            EventRecordDetail::EventDetail(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for EventRecord {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_word\":");
        crate::rt::Dump::dump(&self.hdr_word, o);
        o.push_str(",\"category\":");
        crate::rt::Dump::dump(&self.category, o);
        o.push_str(",\"start_lo\":");
        crate::rt::Dump::dump(&self.start_lo, o);
        o.push_str(",\"start_hi\":");
        crate::rt::Dump::dump(&self.start_hi, o);
        o.push_str(",\"start_pad\":");
        crate::rt::Dump::dump(&self.start_pad, o);
        o.push_str(",\"end_lo\":");
        crate::rt::Dump::dump(&self.end_lo, o);
        o.push_str(",\"end_hi\":");
        crate::rt::Dump::dump(&self.end_hi, o);
        o.push_str(",\"end_pad\":");
        crate::rt::Dump::dump(&self.end_pad, o);
        o.push_str(",\"duration_raw\":");
        crate::rt::Dump::dump(&self.duration_raw, o);
        o.push_str(",\"event_type\":");
        crate::rt::Dump::dump(&self.event_type, o);
        o.push_str(",\"detail\":");
        crate::rt::Dump::dump(&self.detail, o);
        o.push_str(",\"hdr_tag\":");
        crate::rt::Dump::dump(&self.hdr_tag(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"slot\":");
        crate::rt::Dump::dump(&self.slot(), o);
        o.push_str(",\"start_ustmr\":");
        crate::rt::Dump::dump(&self.start_ustmr(), o);
        o.push_str(",\"end_ustmr\":");
        crate::rt::Dump::dump(&self.end_ustmr(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EventDetail {
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub event_args: Vec<u8>,
    #[deku(count = "usize::try_from(30_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_26: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for EventDetail {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"event_args\":");
        crate::rt::Dump::dump(&self.event_args, o);
        o.push_str(",\"reserved_26\":");
        crate::rt::Dump::dump(&self.reserved_26, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CondSleep {
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub args_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub req_proc_ustmr: u32,
    #[deku(endian = "little")]
    pub last_pdcch_ustmr: u32,
    #[deku(endian = "little")]
    pub non_crtcl_teardown_ustmr: u32,
    #[deku(endian = "little")]
    pub ss_stop_ustmr: u32,
    #[deku(endian = "little")]
    pub ss_ind_sent_ustmr: u32,
    #[deku(endian = "little")]
    pub tx_lm_dcfg_ustmr: u32,
    #[deku(endian = "little")]
    pub sf_bound_ustmr: u32,
    #[deku(endian = "little")]
    pub cnf_ustmr: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for CondSleep {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"args_raw\":");
        crate::rt::Dump::dump(&self.args_raw, o);
        o.push_str(",\"req_proc_ustmr\":");
        crate::rt::Dump::dump(&self.req_proc_ustmr, o);
        o.push_str(",\"last_pdcch_ustmr\":");
        crate::rt::Dump::dump(&self.last_pdcch_ustmr, o);
        o.push_str(",\"non_crtcl_teardown_ustmr\":");
        crate::rt::Dump::dump(&self.non_crtcl_teardown_ustmr, o);
        o.push_str(",\"ss_stop_ustmr\":");
        crate::rt::Dump::dump(&self.ss_stop_ustmr, o);
        o.push_str(",\"ss_ind_sent_ustmr\":");
        crate::rt::Dump::dump(&self.ss_ind_sent_ustmr, o);
        o.push_str(",\"tx_lm_dcfg_ustmr\":");
        crate::rt::Dump::dump(&self.tx_lm_dcfg_ustmr, o);
        o.push_str(",\"sf_bound_ustmr\":");
        crate::rt::Dump::dump(&self.sf_bound_ustmr, o);
        o.push_str(",\"cnf_ustmr\":");
        crate::rt::Dump::dump(&self.cnf_ustmr, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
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
