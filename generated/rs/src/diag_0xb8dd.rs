// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb8dd.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb8dd, 0")]
pub struct Diag0xb8dd {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb8ddBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb8ddBody {
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "6")]
    V06(V06),
    #[deku(id = "11")]
    V0b(V0b),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb8ddBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb8ddBody::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8ddBody::V06(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8ddBody::V0b(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8ddBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb8dd {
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
pub struct WordPair {
    #[deku(endian = "little")]
    pub w0: i32,
    #[deku(endian = "little")]
    pub w1: i32,
}

impl crate::rt::Dump for WordPair {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"w0\":");
        crate::rt::Dump::dump(&self.w0, o);
        o.push_str(",\"w1\":");
        crate::rt::Dump::dump(&self.w1, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ChainV06 {
    #[deku(endian = "little")]
    pub ftl_snr: u32,
    #[deku(endian = "little")]
    pub ftl_snr_filt: u32,
    #[deku(endian = "little")]
    pub rsrp: i32,
}

impl crate::rt::Dump for ChainV06 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ftl_snr\":");
        crate::rt::Dump::dump(&self.ftl_snr, o);
        o.push_str(",\"ftl_snr_filt\":");
        crate::rt::Dump::dump(&self.ftl_snr_filt, o);
        o.push_str(",\"rsrp\":");
        crate::rt::Dump::dump(&self.rsrp, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ChainV0b {
    #[deku(endian = "little")]
    pub ftl_snr: u32,
    #[deku(endian = "little")]
    pub ftl_snr_filt: i32,
    #[deku(endian = "little")]
    pub rsrp: i32,
}

impl crate::rt::Dump for ChainV0b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ftl_snr\":");
        crate::rt::Dump::dump(&self.ftl_snr, o);
        o.push_str(",\"ftl_snr_filt\":");
        crate::rt::Dump::dump(&self.ftl_snr_filt, o);
        o.push_str(",\"rsrp\":");
        crate::rt::Dump::dump(&self.rsrp, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V07 {
    pub hdr_b1: u8,
    pub hdr_b2: u8,
    pub hdr_b3: u8,
    #[deku(endian = "little")]
    pub sfn_word: u16,
    #[deku(endian = "little")]
    pub hdr_word6: u16,
    #[deku(endian = "little")]
    pub hdr_word8: u32,
    #[deku(endian = "little")]
    pub hdr_word12: u32,
    #[deku(endian = "little")]
    pub hdr_word16: u32,
    #[deku(endian = "little")]
    pub hdr_word20: u32,
    #[deku(endian = "little")]
    pub hdr_word24: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pairs_28: Vec<WordPair>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub words_60: Vec<u32>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub ftl_snr: Vec<u32>,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub rf_freq_khz: u32,
    #[deku(endian = "little")]
    pub rf_freq_khz_dup: u32,
    #[deku(endian = "little")]
    pub xo_freq_error_q45: i32,
    #[deku(endian = "little")]
    pub word_108: u32,
    #[deku(endian = "little")]
    pub const_112: u32,
    #[deku(endian = "little")]
    pub word_116: i32,
    #[deku(count = "usize::try_from(28_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_120: Vec<u8>,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub quad_148: Vec<u8>,
    #[deku(endian = "little")]
    pub word_152: u32,
    #[deku(endian = "little")]
    pub word_156: u32,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_bytes(deku::reader, usize::try_from(96_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?); } Ok::<_, DekuError>(v) }", writer = "{ for x in rx_blocks.iter() { crate::rt::write_bytes(deku::writer, x)?; } Ok::<_, DekuError>(()) }")]
    pub rx_blocks: Vec<Vec<u8>>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V07 {
    pub fn sfn(&self) -> i64 {
        (self.sfn_word as i64) & 1023_i64
    }
    pub fn sfn_word_hi6(&self) -> i64 {
        (self.sfn_word as i64) >> 10_i64
    }
    pub fn pci(&self) -> i64 {
        (((self.hdr_word6 as i64) & 255_i64) << 2_i64) | ((self.sfn_word as i64) >> 14_i64)
    }
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_b2\":");
        crate::rt::Dump::dump(&self.hdr_b2, o);
        o.push_str(",\"hdr_b3\":");
        crate::rt::Dump::dump(&self.hdr_b3, o);
        o.push_str(",\"sfn_word\":");
        crate::rt::Dump::dump(&self.sfn_word, o);
        o.push_str(",\"hdr_word6\":");
        crate::rt::Dump::dump(&self.hdr_word6, o);
        o.push_str(",\"hdr_word8\":");
        crate::rt::Dump::dump(&self.hdr_word8, o);
        o.push_str(",\"hdr_word12\":");
        crate::rt::Dump::dump(&self.hdr_word12, o);
        o.push_str(",\"hdr_word16\":");
        crate::rt::Dump::dump(&self.hdr_word16, o);
        o.push_str(",\"hdr_word20\":");
        crate::rt::Dump::dump(&self.hdr_word20, o);
        o.push_str(",\"hdr_word24\":");
        crate::rt::Dump::dump(&self.hdr_word24, o);
        o.push_str(",\"pairs_28\":");
        crate::rt::Dump::dump(&self.pairs_28, o);
        o.push_str(",\"words_60\":");
        crate::rt::Dump::dump(&self.words_60, o);
        o.push_str(",\"ftl_snr\":");
        crate::rt::Dump::dump(&self.ftl_snr, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"rf_freq_khz\":");
        crate::rt::Dump::dump(&self.rf_freq_khz, o);
        o.push_str(",\"rf_freq_khz_dup\":");
        crate::rt::Dump::dump(&self.rf_freq_khz_dup, o);
        o.push_str(",\"xo_freq_error_q45\":");
        crate::rt::Dump::dump(&self.xo_freq_error_q45, o);
        o.push_str(",\"word_108\":");
        crate::rt::Dump::dump(&self.word_108, o);
        o.push_str(",\"const_112\":");
        crate::rt::Dump::dump(&self.const_112, o);
        o.push_str(",\"word_116\":");
        crate::rt::Dump::dump(&self.word_116, o);
        o.push_str(",\"raw_120\":");
        crate::rt::Dump::dump(&self.raw_120, o);
        o.push_str(",\"quad_148\":");
        crate::rt::Dump::dump(&self.quad_148, o);
        o.push_str(",\"word_152\":");
        crate::rt::Dump::dump(&self.word_152, o);
        o.push_str(",\"word_156\":");
        crate::rt::Dump::dump(&self.word_156, o);
        o.push_str(",\"rx_blocks\":");
        crate::rt::Dump::dump(&self.rx_blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"sfn_word_hi6\":");
        crate::rt::Dump::dump(&self.sfn_word_hi6(), o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06 {
    pub hdr_b1: u8,
    pub hdr_b2: u8,
    pub hdr_b3: u8,
    #[deku(endian = "little")]
    pub sfn_word: u16,
    #[deku(endian = "little")]
    pub hdr_word6: u16,
    #[deku(endian = "little")]
    pub hdr_word8: u32,
    #[deku(endian = "little")]
    pub hdr_word12: u32,
    #[deku(endian = "little")]
    pub hdr_word16: u32,
    #[deku(endian = "little")]
    pub hdr_word20: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pairs_24: Vec<WordPair>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub words_56: Vec<u32>,
    #[deku(endian = "little")]
    pub xo_freq_error_q45: i32,
    #[deku(endian = "little")]
    pub word_76: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub chains: Vec<ChainV06>,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub word_132: u32,
    #[deku(count = "usize::try_from(56_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_136: Vec<u8>,
    #[deku(endian = "little")]
    pub word_192: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_196: Vec<u8>,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_bytes(deku::reader, usize::try_from(96_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?); } Ok::<_, DekuError>(v) }", writer = "{ for x in rx_blocks.iter() { crate::rt::write_bytes(deku::writer, x)?; } Ok::<_, DekuError>(()) }")]
    pub rx_blocks: Vec<Vec<u8>>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V06 {
    pub fn sfn(&self) -> i64 {
        (self.sfn_word as i64) & 1023_i64
    }
    pub fn sfn_word_hi6(&self) -> i64 {
        (self.sfn_word as i64) >> 10_i64
    }
    pub fn pci(&self) -> i64 {
        (((self.hdr_word6 as i64) & 255_i64) << 2_i64) | ((self.sfn_word as i64) >> 14_i64)
    }
}

impl crate::rt::Dump for V06 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_b2\":");
        crate::rt::Dump::dump(&self.hdr_b2, o);
        o.push_str(",\"hdr_b3\":");
        crate::rt::Dump::dump(&self.hdr_b3, o);
        o.push_str(",\"sfn_word\":");
        crate::rt::Dump::dump(&self.sfn_word, o);
        o.push_str(",\"hdr_word6\":");
        crate::rt::Dump::dump(&self.hdr_word6, o);
        o.push_str(",\"hdr_word8\":");
        crate::rt::Dump::dump(&self.hdr_word8, o);
        o.push_str(",\"hdr_word12\":");
        crate::rt::Dump::dump(&self.hdr_word12, o);
        o.push_str(",\"hdr_word16\":");
        crate::rt::Dump::dump(&self.hdr_word16, o);
        o.push_str(",\"hdr_word20\":");
        crate::rt::Dump::dump(&self.hdr_word20, o);
        o.push_str(",\"pairs_24\":");
        crate::rt::Dump::dump(&self.pairs_24, o);
        o.push_str(",\"words_56\":");
        crate::rt::Dump::dump(&self.words_56, o);
        o.push_str(",\"xo_freq_error_q45\":");
        crate::rt::Dump::dump(&self.xo_freq_error_q45, o);
        o.push_str(",\"word_76\":");
        crate::rt::Dump::dump(&self.word_76, o);
        o.push_str(",\"chains\":");
        crate::rt::Dump::dump(&self.chains, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"word_132\":");
        crate::rt::Dump::dump(&self.word_132, o);
        o.push_str(",\"raw_136\":");
        crate::rt::Dump::dump(&self.raw_136, o);
        o.push_str(",\"word_192\":");
        crate::rt::Dump::dump(&self.word_192, o);
        o.push_str(",\"reserved_196\":");
        crate::rt::Dump::dump(&self.reserved_196, o);
        o.push_str(",\"rx_blocks\":");
        crate::rt::Dump::dump(&self.rx_blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"sfn_word_hi6\":");
        crate::rt::Dump::dump(&self.sfn_word_hi6(), o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0b {
    pub hdr_b1: u8,
    pub hdr_b2: u8,
    pub hdr_b3: u8,
    #[deku(endian = "little")]
    pub sfn_word: u16,
    #[deku(endian = "little")]
    pub hdr_word6: u16,
    #[deku(endian = "little")]
    pub hdr_word8: u32,
    #[deku(endian = "little")]
    pub hdr_word12: u32,
    #[deku(endian = "little")]
    pub hdr_word16: u32,
    #[deku(endian = "little")]
    pub hdr_word20: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pairs_24: Vec<WordPair>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub words_56: Vec<u32>,
    #[deku(endian = "little")]
    pub xo_freq_error_q45: i32,
    #[deku(endian = "little")]
    pub word_76: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub chains: Vec<ChainV0b>,
    #[deku(endian = "little")]
    pub rf_freq_khz: u32,
    #[deku(endian = "little")]
    pub rf_freq_khz_dup: u32,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub word_140: u32,
    #[deku(count = "usize::try_from(60_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_144: Vec<u8>,
    #[deku(endian = "little")]
    pub word_204: u32,
    #[deku(endian = "little")]
    pub word_208: u32,
    #[deku(endian = "little")]
    pub word_212: u32,
    #[deku(endian = "little", count = "usize::try_from(11_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub words_216: Vec<i32>,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_bytes(deku::reader, usize::try_from(96_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?); } Ok::<_, DekuError>(v) }", writer = "{ for x in rx_blocks.iter() { crate::rt::write_bytes(deku::writer, x)?; } Ok::<_, DekuError>(()) }")]
    pub rx_blocks: Vec<Vec<u8>>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V0b {
    pub fn sfn(&self) -> i64 {
        (self.sfn_word as i64) & 1023_i64
    }
    pub fn sfn_word_hi6(&self) -> i64 {
        (self.sfn_word as i64) >> 10_i64
    }
    pub fn pci(&self) -> i64 {
        (((self.hdr_word6 as i64) & 255_i64) << 2_i64) | ((self.sfn_word as i64) >> 14_i64)
    }
}

impl crate::rt::Dump for V0b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_b2\":");
        crate::rt::Dump::dump(&self.hdr_b2, o);
        o.push_str(",\"hdr_b3\":");
        crate::rt::Dump::dump(&self.hdr_b3, o);
        o.push_str(",\"sfn_word\":");
        crate::rt::Dump::dump(&self.sfn_word, o);
        o.push_str(",\"hdr_word6\":");
        crate::rt::Dump::dump(&self.hdr_word6, o);
        o.push_str(",\"hdr_word8\":");
        crate::rt::Dump::dump(&self.hdr_word8, o);
        o.push_str(",\"hdr_word12\":");
        crate::rt::Dump::dump(&self.hdr_word12, o);
        o.push_str(",\"hdr_word16\":");
        crate::rt::Dump::dump(&self.hdr_word16, o);
        o.push_str(",\"hdr_word20\":");
        crate::rt::Dump::dump(&self.hdr_word20, o);
        o.push_str(",\"pairs_24\":");
        crate::rt::Dump::dump(&self.pairs_24, o);
        o.push_str(",\"words_56\":");
        crate::rt::Dump::dump(&self.words_56, o);
        o.push_str(",\"xo_freq_error_q45\":");
        crate::rt::Dump::dump(&self.xo_freq_error_q45, o);
        o.push_str(",\"word_76\":");
        crate::rt::Dump::dump(&self.word_76, o);
        o.push_str(",\"chains\":");
        crate::rt::Dump::dump(&self.chains, o);
        o.push_str(",\"rf_freq_khz\":");
        crate::rt::Dump::dump(&self.rf_freq_khz, o);
        o.push_str(",\"rf_freq_khz_dup\":");
        crate::rt::Dump::dump(&self.rf_freq_khz_dup, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"word_140\":");
        crate::rt::Dump::dump(&self.word_140, o);
        o.push_str(",\"raw_144\":");
        crate::rt::Dump::dump(&self.raw_144, o);
        o.push_str(",\"word_204\":");
        crate::rt::Dump::dump(&self.word_204, o);
        o.push_str(",\"word_208\":");
        crate::rt::Dump::dump(&self.word_208, o);
        o.push_str(",\"word_212\":");
        crate::rt::Dump::dump(&self.word_212, o);
        o.push_str(",\"words_216\":");
        crate::rt::Dump::dump(&self.words_216, o);
        o.push_str(",\"rx_blocks\":");
        crate::rt::Dump::dump(&self.rx_blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"sfn_word_hi6\":");
        crate::rt::Dump::dump(&self.sfn_word_hi6(), o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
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
