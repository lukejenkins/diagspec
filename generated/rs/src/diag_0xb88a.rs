// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb88a.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb88a, 0")]
pub struct Diag0xb88a {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb88aBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb88aBody {
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "10")]
    V0a(V0a),
    #[deku(id = "14")]
    V0e(V0e),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb88aBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb88aBody::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0xb88aBody::V0a(v) => crate::rt::Dump::dump(v, o),
            Diag0xb88aBody::V0e(v) => crate::rt::Dump::dump(v, o),
            Diag0xb88aBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb88a {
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
pub struct V07 {
    #[deku(count = "usize::try_from(15_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_001: Vec<u8>,
    pub preamble_tx_counter: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_017: Vec<u8>,
    pub contention_type: u8,
    pub msg_bitmask: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_024: Vec<u8>,
    #[deku(endian = "little")]
    pub msg1_time: u16,
    #[deku(endian = "little")]
    pub msg1_time_hi: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_032: Vec<u8>,
    pub preamble_index: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_036: Vec<u8>,
    #[deku(endian = "little")]
    pub root_sequence_u: u16,
    #[deku(endian = "little")]
    pub cyclic_shift: u16,
    #[deku(endian = "little")]
    pub ra_rnti: u16,
    #[deku(endian = "little")]
    pub rar_window_start_time: u16,
    #[deku(endian = "little")]
    pub rar_window_start_time_hi: u16,
    #[deku(endian = "little")]
    pub rar_window_end_time: u16,
    #[deku(endian = "little")]
    pub rar_window_end_time_hi: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_052: Vec<u8>,
    #[deku(endian = "little")]
    pub msg2_time: u16,
    #[deku(endian = "little")]
    pub msg2_time_hi: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_060: Vec<u8>,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_066: Vec<u8>,
    #[deku(endian = "little")]
    pub msg3_time: u16,
    #[deku(endian = "little")]
    pub msg3_time_hi: u16,
    #[deku(endian = "little")]
    pub rar_ul_grant: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_076: Vec<u8>,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg3_ccch_sdu: Vec<u8>,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_086: Vec<u8>,
    #[deku(endian = "little")]
    pub msg4_time: u16,
    #[deku(endian = "little")]
    pub msg4_time_hi: u16,
    #[deku(endian = "little")]
    pub cr_timer_start_time: u16,
    #[deku(endian = "little")]
    pub cr_timer_start_time_hi: u16,
    #[deku(endian = "little")]
    pub cr_timer_end_time: u16,
    #[deku(endian = "little")]
    pub cr_timer_end_time_hi: u16,
    #[deku(endian = "little")]
    pub post_rach_rnti: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_106: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_001\":");
        crate::rt::Dump::dump(&self.raw_001, o);
        o.push_str(",\"preamble_tx_counter\":");
        crate::rt::Dump::dump(&self.preamble_tx_counter, o);
        o.push_str(",\"raw_017\":");
        crate::rt::Dump::dump(&self.raw_017, o);
        o.push_str(",\"contention_type\":");
        crate::rt::Dump::dump(&self.contention_type, o);
        o.push_str(",\"msg_bitmask\":");
        crate::rt::Dump::dump(&self.msg_bitmask, o);
        o.push_str(",\"raw_024\":");
        crate::rt::Dump::dump(&self.raw_024, o);
        o.push_str(",\"msg1_time\":");
        crate::rt::Dump::dump(&self.msg1_time, o);
        o.push_str(",\"msg1_time_hi\":");
        crate::rt::Dump::dump(&self.msg1_time_hi, o);
        o.push_str(",\"raw_032\":");
        crate::rt::Dump::dump(&self.raw_032, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"raw_036\":");
        crate::rt::Dump::dump(&self.raw_036, o);
        o.push_str(",\"root_sequence_u\":");
        crate::rt::Dump::dump(&self.root_sequence_u, o);
        o.push_str(",\"cyclic_shift\":");
        crate::rt::Dump::dump(&self.cyclic_shift, o);
        o.push_str(",\"ra_rnti\":");
        crate::rt::Dump::dump(&self.ra_rnti, o);
        o.push_str(",\"rar_window_start_time\":");
        crate::rt::Dump::dump(&self.rar_window_start_time, o);
        o.push_str(",\"rar_window_start_time_hi\":");
        crate::rt::Dump::dump(&self.rar_window_start_time_hi, o);
        o.push_str(",\"rar_window_end_time\":");
        crate::rt::Dump::dump(&self.rar_window_end_time, o);
        o.push_str(",\"rar_window_end_time_hi\":");
        crate::rt::Dump::dump(&self.rar_window_end_time_hi, o);
        o.push_str(",\"raw_052\":");
        crate::rt::Dump::dump(&self.raw_052, o);
        o.push_str(",\"msg2_time\":");
        crate::rt::Dump::dump(&self.msg2_time, o);
        o.push_str(",\"msg2_time_hi\":");
        crate::rt::Dump::dump(&self.msg2_time_hi, o);
        o.push_str(",\"raw_060\":");
        crate::rt::Dump::dump(&self.raw_060, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"raw_066\":");
        crate::rt::Dump::dump(&self.raw_066, o);
        o.push_str(",\"msg3_time\":");
        crate::rt::Dump::dump(&self.msg3_time, o);
        o.push_str(",\"msg3_time_hi\":");
        crate::rt::Dump::dump(&self.msg3_time_hi, o);
        o.push_str(",\"rar_ul_grant\":");
        crate::rt::Dump::dump(&self.rar_ul_grant, o);
        o.push_str(",\"raw_076\":");
        crate::rt::Dump::dump(&self.raw_076, o);
        o.push_str(",\"msg3_ccch_sdu\":");
        crate::rt::Dump::dump(&self.msg3_ccch_sdu, o);
        o.push_str(",\"raw_086\":");
        crate::rt::Dump::dump(&self.raw_086, o);
        o.push_str(",\"msg4_time\":");
        crate::rt::Dump::dump(&self.msg4_time, o);
        o.push_str(",\"msg4_time_hi\":");
        crate::rt::Dump::dump(&self.msg4_time_hi, o);
        o.push_str(",\"cr_timer_start_time\":");
        crate::rt::Dump::dump(&self.cr_timer_start_time, o);
        o.push_str(",\"cr_timer_start_time_hi\":");
        crate::rt::Dump::dump(&self.cr_timer_start_time_hi, o);
        o.push_str(",\"cr_timer_end_time\":");
        crate::rt::Dump::dump(&self.cr_timer_end_time, o);
        o.push_str(",\"cr_timer_end_time_hi\":");
        crate::rt::Dump::dump(&self.cr_timer_end_time_hi, o);
        o.push_str(",\"post_rach_rnti\":");
        crate::rt::Dump::dump(&self.post_rach_rnti, o);
        o.push_str(",\"raw_106\":");
        crate::rt::Dump::dump(&self.raw_106, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0a {
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_001: Vec<u8>,
    pub preamble_tx_counter: u8,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_009: Vec<u8>,
    pub contention_type: u8,
    pub msg_bitmask: u8,
    #[deku(count = "usize::try_from(48_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_020: Vec<u8>,
    #[deku(endian = "little")]
    pub msg1_time: u16,
    #[deku(endian = "little")]
    pub msg1_time_hi: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_072: Vec<u8>,
    #[deku(endian = "little")]
    pub root_sequence_u: u16,
    #[deku(endian = "little")]
    pub preamble_index: u16,
    #[deku(endian = "little")]
    pub cyclic_shift: u16,
    #[deku(endian = "little")]
    pub n_cs: u16,
    #[deku(endian = "little")]
    pub ra_rnti: u16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_086: Vec<u8>,
    #[deku(endian = "little")]
    pub rar_window_start_time: u16,
    #[deku(endian = "little")]
    pub rar_window_start_time_hi: u16,
    #[deku(endian = "little")]
    pub rar_window_end_time: u16,
    #[deku(endian = "little")]
    pub rar_window_end_time_hi: u16,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_100: Vec<u8>,
    #[deku(endian = "little")]
    pub msg2_time: u16,
    #[deku(endian = "little")]
    pub msg2_time_hi: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_116: Vec<u8>,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_122: Vec<u8>,
    #[deku(endian = "little")]
    pub rapid: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_134: Vec<u8>,
    #[deku(endian = "little")]
    pub msg3_time: u16,
    #[deku(endian = "little")]
    pub msg3_time_hi: u16,
    #[deku(endian = "little")]
    pub rar_ul_grant: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_144: Vec<u8>,
    #[deku(endian = "little")]
    pub msg3_c_rnti: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_150: Vec<u8>,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg3_ccch_sdu: Vec<u8>,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_158: Vec<u8>,
    #[deku(endian = "little")]
    pub msg4_time: u16,
    #[deku(endian = "little")]
    pub msg4_time_hi: u16,
    #[deku(endian = "little")]
    pub cr_timer_start_time: u16,
    #[deku(endian = "little")]
    pub cr_timer_start_time_hi: u16,
    #[deku(endian = "little")]
    pub cr_timer_end_time: u16,
    #[deku(endian = "little")]
    pub cr_timer_end_time_hi: u16,
    #[deku(endian = "little")]
    pub post_rach_rnti: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_178: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_001\":");
        crate::rt::Dump::dump(&self.raw_001, o);
        o.push_str(",\"preamble_tx_counter\":");
        crate::rt::Dump::dump(&self.preamble_tx_counter, o);
        o.push_str(",\"raw_009\":");
        crate::rt::Dump::dump(&self.raw_009, o);
        o.push_str(",\"contention_type\":");
        crate::rt::Dump::dump(&self.contention_type, o);
        o.push_str(",\"msg_bitmask\":");
        crate::rt::Dump::dump(&self.msg_bitmask, o);
        o.push_str(",\"raw_020\":");
        crate::rt::Dump::dump(&self.raw_020, o);
        o.push_str(",\"msg1_time\":");
        crate::rt::Dump::dump(&self.msg1_time, o);
        o.push_str(",\"msg1_time_hi\":");
        crate::rt::Dump::dump(&self.msg1_time_hi, o);
        o.push_str(",\"raw_072\":");
        crate::rt::Dump::dump(&self.raw_072, o);
        o.push_str(",\"root_sequence_u\":");
        crate::rt::Dump::dump(&self.root_sequence_u, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"cyclic_shift\":");
        crate::rt::Dump::dump(&self.cyclic_shift, o);
        o.push_str(",\"n_cs\":");
        crate::rt::Dump::dump(&self.n_cs, o);
        o.push_str(",\"ra_rnti\":");
        crate::rt::Dump::dump(&self.ra_rnti, o);
        o.push_str(",\"raw_086\":");
        crate::rt::Dump::dump(&self.raw_086, o);
        o.push_str(",\"rar_window_start_time\":");
        crate::rt::Dump::dump(&self.rar_window_start_time, o);
        o.push_str(",\"rar_window_start_time_hi\":");
        crate::rt::Dump::dump(&self.rar_window_start_time_hi, o);
        o.push_str(",\"rar_window_end_time\":");
        crate::rt::Dump::dump(&self.rar_window_end_time, o);
        o.push_str(",\"rar_window_end_time_hi\":");
        crate::rt::Dump::dump(&self.rar_window_end_time_hi, o);
        o.push_str(",\"raw_100\":");
        crate::rt::Dump::dump(&self.raw_100, o);
        o.push_str(",\"msg2_time\":");
        crate::rt::Dump::dump(&self.msg2_time, o);
        o.push_str(",\"msg2_time_hi\":");
        crate::rt::Dump::dump(&self.msg2_time_hi, o);
        o.push_str(",\"raw_116\":");
        crate::rt::Dump::dump(&self.raw_116, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"raw_122\":");
        crate::rt::Dump::dump(&self.raw_122, o);
        o.push_str(",\"rapid\":");
        crate::rt::Dump::dump(&self.rapid, o);
        o.push_str(",\"raw_134\":");
        crate::rt::Dump::dump(&self.raw_134, o);
        o.push_str(",\"msg3_time\":");
        crate::rt::Dump::dump(&self.msg3_time, o);
        o.push_str(",\"msg3_time_hi\":");
        crate::rt::Dump::dump(&self.msg3_time_hi, o);
        o.push_str(",\"rar_ul_grant\":");
        crate::rt::Dump::dump(&self.rar_ul_grant, o);
        o.push_str(",\"raw_144\":");
        crate::rt::Dump::dump(&self.raw_144, o);
        o.push_str(",\"msg3_c_rnti\":");
        crate::rt::Dump::dump(&self.msg3_c_rnti, o);
        o.push_str(",\"raw_150\":");
        crate::rt::Dump::dump(&self.raw_150, o);
        o.push_str(",\"msg3_ccch_sdu\":");
        crate::rt::Dump::dump(&self.msg3_ccch_sdu, o);
        o.push_str(",\"raw_158\":");
        crate::rt::Dump::dump(&self.raw_158, o);
        o.push_str(",\"msg4_time\":");
        crate::rt::Dump::dump(&self.msg4_time, o);
        o.push_str(",\"msg4_time_hi\":");
        crate::rt::Dump::dump(&self.msg4_time_hi, o);
        o.push_str(",\"cr_timer_start_time\":");
        crate::rt::Dump::dump(&self.cr_timer_start_time, o);
        o.push_str(",\"cr_timer_start_time_hi\":");
        crate::rt::Dump::dump(&self.cr_timer_start_time_hi, o);
        o.push_str(",\"cr_timer_end_time\":");
        crate::rt::Dump::dump(&self.cr_timer_end_time, o);
        o.push_str(",\"cr_timer_end_time_hi\":");
        crate::rt::Dump::dump(&self.cr_timer_end_time_hi, o);
        o.push_str(",\"post_rach_rnti\":");
        crate::rt::Dump::dump(&self.post_rach_rnti, o);
        o.push_str(",\"raw_178\":");
        crate::rt::Dump::dump(&self.raw_178, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0e {
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_001: Vec<u8>,
    pub preamble_tx_counter: u8,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_009: Vec<u8>,
    pub contention_type: u8,
    pub msg_bitmask: u8,
    #[deku(count = "usize::try_from(64_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_020: Vec<u8>,
    #[deku(endian = "little")]
    pub msg1_time: u16,
    #[deku(endian = "little")]
    pub msg1_time_hi: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_088: Vec<u8>,
    #[deku(endian = "little")]
    pub root_sequence_u: u16,
    #[deku(endian = "little")]
    pub preamble_index: u16,
    #[deku(endian = "little")]
    pub cyclic_shift: u16,
    #[deku(endian = "little")]
    pub n_cs: u16,
    #[deku(endian = "little")]
    pub ra_rnti: u16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_102: Vec<u8>,
    #[deku(endian = "little")]
    pub rar_window_start_time: u16,
    #[deku(endian = "little")]
    pub rar_window_start_time_hi: u16,
    #[deku(endian = "little")]
    pub rar_window_end_time: u16,
    #[deku(endian = "little")]
    pub rar_window_end_time_hi: u16,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_116: Vec<u8>,
    #[deku(endian = "little")]
    pub msg2_time: u16,
    #[deku(endian = "little")]
    pub msg2_time_hi: u16,
    #[deku(endian = "little")]
    pub rar_ul_grant: u32,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_136: Vec<u8>,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_142: Vec<u8>,
    #[deku(endian = "little")]
    pub rapid: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_154: Vec<u8>,
    #[deku(endian = "little")]
    pub msg3_time: u16,
    #[deku(endian = "little")]
    pub msg3_time_hi: u16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_160: Vec<u8>,
    #[deku(endian = "little")]
    pub msg3_c_rnti: u16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg3_ccch_sdu: Vec<u8>,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_174: Vec<u8>,
    #[deku(endian = "little")]
    pub msg4_time: u16,
    #[deku(endian = "little")]
    pub msg4_time_hi: u16,
    #[deku(endian = "little")]
    pub cr_timer_start_time: u16,
    #[deku(endian = "little")]
    pub cr_timer_start_time_hi: u16,
    #[deku(endian = "little")]
    pub cr_timer_end_time: u16,
    #[deku(endian = "little")]
    pub cr_timer_end_time_hi: u16,
    #[deku(endian = "little")]
    pub post_rach_rnti: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_194: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_001\":");
        crate::rt::Dump::dump(&self.raw_001, o);
        o.push_str(",\"preamble_tx_counter\":");
        crate::rt::Dump::dump(&self.preamble_tx_counter, o);
        o.push_str(",\"raw_009\":");
        crate::rt::Dump::dump(&self.raw_009, o);
        o.push_str(",\"contention_type\":");
        crate::rt::Dump::dump(&self.contention_type, o);
        o.push_str(",\"msg_bitmask\":");
        crate::rt::Dump::dump(&self.msg_bitmask, o);
        o.push_str(",\"raw_020\":");
        crate::rt::Dump::dump(&self.raw_020, o);
        o.push_str(",\"msg1_time\":");
        crate::rt::Dump::dump(&self.msg1_time, o);
        o.push_str(",\"msg1_time_hi\":");
        crate::rt::Dump::dump(&self.msg1_time_hi, o);
        o.push_str(",\"raw_088\":");
        crate::rt::Dump::dump(&self.raw_088, o);
        o.push_str(",\"root_sequence_u\":");
        crate::rt::Dump::dump(&self.root_sequence_u, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"cyclic_shift\":");
        crate::rt::Dump::dump(&self.cyclic_shift, o);
        o.push_str(",\"n_cs\":");
        crate::rt::Dump::dump(&self.n_cs, o);
        o.push_str(",\"ra_rnti\":");
        crate::rt::Dump::dump(&self.ra_rnti, o);
        o.push_str(",\"raw_102\":");
        crate::rt::Dump::dump(&self.raw_102, o);
        o.push_str(",\"rar_window_start_time\":");
        crate::rt::Dump::dump(&self.rar_window_start_time, o);
        o.push_str(",\"rar_window_start_time_hi\":");
        crate::rt::Dump::dump(&self.rar_window_start_time_hi, o);
        o.push_str(",\"rar_window_end_time\":");
        crate::rt::Dump::dump(&self.rar_window_end_time, o);
        o.push_str(",\"rar_window_end_time_hi\":");
        crate::rt::Dump::dump(&self.rar_window_end_time_hi, o);
        o.push_str(",\"raw_116\":");
        crate::rt::Dump::dump(&self.raw_116, o);
        o.push_str(",\"msg2_time\":");
        crate::rt::Dump::dump(&self.msg2_time, o);
        o.push_str(",\"msg2_time_hi\":");
        crate::rt::Dump::dump(&self.msg2_time_hi, o);
        o.push_str(",\"rar_ul_grant\":");
        crate::rt::Dump::dump(&self.rar_ul_grant, o);
        o.push_str(",\"raw_136\":");
        crate::rt::Dump::dump(&self.raw_136, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"raw_142\":");
        crate::rt::Dump::dump(&self.raw_142, o);
        o.push_str(",\"rapid\":");
        crate::rt::Dump::dump(&self.rapid, o);
        o.push_str(",\"raw_154\":");
        crate::rt::Dump::dump(&self.raw_154, o);
        o.push_str(",\"msg3_time\":");
        crate::rt::Dump::dump(&self.msg3_time, o);
        o.push_str(",\"msg3_time_hi\":");
        crate::rt::Dump::dump(&self.msg3_time_hi, o);
        o.push_str(",\"raw_160\":");
        crate::rt::Dump::dump(&self.raw_160, o);
        o.push_str(",\"msg3_c_rnti\":");
        crate::rt::Dump::dump(&self.msg3_c_rnti, o);
        o.push_str(",\"msg3_ccch_sdu\":");
        crate::rt::Dump::dump(&self.msg3_ccch_sdu, o);
        o.push_str(",\"raw_174\":");
        crate::rt::Dump::dump(&self.raw_174, o);
        o.push_str(",\"msg4_time\":");
        crate::rt::Dump::dump(&self.msg4_time, o);
        o.push_str(",\"msg4_time_hi\":");
        crate::rt::Dump::dump(&self.msg4_time_hi, o);
        o.push_str(",\"cr_timer_start_time\":");
        crate::rt::Dump::dump(&self.cr_timer_start_time, o);
        o.push_str(",\"cr_timer_start_time_hi\":");
        crate::rt::Dump::dump(&self.cr_timer_start_time_hi, o);
        o.push_str(",\"cr_timer_end_time\":");
        crate::rt::Dump::dump(&self.cr_timer_end_time, o);
        o.push_str(",\"cr_timer_end_time_hi\":");
        crate::rt::Dump::dump(&self.cr_timer_end_time_hi, o);
        o.push_str(",\"post_rach_rnti\":");
        crate::rt::Dump::dump(&self.post_rach_rnti, o);
        o.push_str(",\"raw_194\":");
        crate::rt::Dump::dump(&self.raw_194, o);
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
