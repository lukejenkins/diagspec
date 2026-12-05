// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb176.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb176, 0")]
pub struct Diag0xb176 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb176Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb176Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "3")]
    V03(V03),
    #[deku(id = "16")]
    V10V20Id10(V10V20),
    #[deku(id = "32")]
    V10V20Id20(V10V20),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb176Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb176Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb176Body::V03(v) => crate::rt::Dump::dump(v, o),
            Diag0xb176Body::V10V20Id10(v) => crate::rt::Dump::dump(v, o),
            Diag0xb176Body::V10V20Id20(v) => crate::rt::Dump::dump(v, o),
            Diag0xb176Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb176 {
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
pub struct V01 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u16,
    pub header_byte: u8,
    pub reserved_7: u8,
    #[deku(endian = "little")]
    pub count_word: u32,
    #[deku(endian = "little", count = "usize::try_from(((*count_word as i64) >> 20_i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub black_cell_pcis: Vec<u32>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 26_i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<Cell>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 23_i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pbch: Vec<Pbch>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V01 {
    pub fn band_index(&self) -> i64 {
        (self.header_byte as i64) & 63_i64
    }
    pub fn tdd(&self) -> i64 {
        ((self.header_byte as i64) >> 6_i64) & 1_i64
    }
    pub fn acq_failed(&self) -> i64 {
        (self.header_byte as i64) >> 7_i64
    }
    pub fn header_raw(&self) -> i64 {
        ((self.reserved_7 as i64) << 20_i64) | ((self.count_word as i64) & 1048575_i64)
    }
    pub fn n_black(&self) -> i64 {
        ((self.count_word as i64) >> 20_i64) & 7_i64
    }
    pub fn n_pbch(&self) -> i64 {
        ((self.count_word as i64) >> 23_i64) & 7_i64
    }
    pub fn n_cell(&self) -> i64 {
        ((self.count_word as i64) >> 26_i64) & 31_i64
    }
    pub fn count_word_hi1(&self) -> i64 {
        (self.count_word as i64) >> 31_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"header_byte\":");
        crate::rt::Dump::dump(&self.header_byte, o);
        o.push_str(",\"reserved_7\":");
        crate::rt::Dump::dump(&self.reserved_7, o);
        o.push_str(",\"count_word\":");
        crate::rt::Dump::dump(&self.count_word, o);
        o.push_str(",\"black_cell_pcis\":");
        crate::rt::Dump::dump(&self.black_cell_pcis, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"pbch\":");
        crate::rt::Dump::dump(&self.pbch, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"band_index\":");
        crate::rt::Dump::dump(&self.band_index(), o);
        o.push_str(",\"tdd\":");
        crate::rt::Dump::dump(&self.tdd(), o);
        o.push_str(",\"acq_failed\":");
        crate::rt::Dump::dump(&self.acq_failed(), o);
        o.push_str(",\"header_raw\":");
        crate::rt::Dump::dump(&self.header_raw(), o);
        o.push_str(",\"n_black\":");
        crate::rt::Dump::dump(&self.n_black(), o);
        o.push_str(",\"n_pbch\":");
        crate::rt::Dump::dump(&self.n_pbch(), o);
        o.push_str(",\"n_cell\":");
        crate::rt::Dump::dump(&self.n_cell(), o);
        o.push_str(",\"count_word_hi1\":");
        crate::rt::Dump::dump(&self.count_word_hi1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V03 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub header_word: u32,
    #[deku(endian = "little")]
    pub count_word: u32,
    #[deku(endian = "little", count = "usize::try_from((*header_word as i64) >> 28_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub black_cell_pcis: Vec<u32>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 3_i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<Cell>,
    #[deku(count = "usize::try_from((*count_word as i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pbch: Vec<Pbch>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V03 {
    pub fn band_index(&self) -> i64 {
        (self.header_word as i64) & 63_i64
    }
    pub fn tdd(&self) -> i64 {
        ((self.header_word as i64) >> 6_i64) & 1_i64
    }
    pub fn acq_failed(&self) -> i64 {
        ((self.header_word as i64) >> 7_i64) & 1_i64
    }
    pub fn header_raw(&self) -> i64 {
        ((self.header_word as i64) >> 8_i64) & 1048575_i64
    }
    pub fn n_black(&self) -> i64 {
        (self.header_word as i64) >> 28_i64
    }
    pub fn n_pbch(&self) -> i64 {
        (self.count_word as i64) & 7_i64
    }
    pub fn n_cell(&self) -> i64 {
        ((self.count_word as i64) >> 3_i64) & 31_i64
    }
    pub fn count_word_hi24(&self) -> i64 {
        (self.count_word as i64) >> 8_i64
    }
}

impl crate::rt::Dump for V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"count_word\":");
        crate::rt::Dump::dump(&self.count_word, o);
        o.push_str(",\"black_cell_pcis\":");
        crate::rt::Dump::dump(&self.black_cell_pcis, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"pbch\":");
        crate::rt::Dump::dump(&self.pbch, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"band_index\":");
        crate::rt::Dump::dump(&self.band_index(), o);
        o.push_str(",\"tdd\":");
        crate::rt::Dump::dump(&self.tdd(), o);
        o.push_str(",\"acq_failed\":");
        crate::rt::Dump::dump(&self.acq_failed(), o);
        o.push_str(",\"header_raw\":");
        crate::rt::Dump::dump(&self.header_raw(), o);
        o.push_str(",\"n_black\":");
        crate::rt::Dump::dump(&self.n_black(), o);
        o.push_str(",\"n_pbch\":");
        crate::rt::Dump::dump(&self.n_pbch(), o);
        o.push_str(",\"n_cell\":");
        crate::rt::Dump::dump(&self.n_cell(), o);
        o.push_str(",\"count_word_hi24\":");
        crate::rt::Dump::dump(&self.count_word_hi24(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V10V20 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub header_word: u32,
    #[deku(endian = "little")]
    pub count_word: u32,
    #[deku(endian = "little", count = "usize::try_from((*count_word as i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub black_cell_pcis: Vec<u32>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 6_i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<Cell>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 3_i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pbch: Vec<Pbch>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V10V20 {
    pub fn band_index(&self) -> i64 {
        (self.header_word as i64) & 255_i64
    }
    pub fn tdd(&self) -> i64 {
        ((self.header_word as i64) >> 8_i64) & 1_i64
    }
    pub fn acq_failed(&self) -> i64 {
        ((self.header_word as i64) >> 9_i64) & 1_i64
    }
    pub fn header_raw(&self) -> i64 {
        (self.header_word as i64) >> 10_i64
    }
    pub fn n_black(&self) -> i64 {
        (self.count_word as i64) & 7_i64
    }
    pub fn n_pbch(&self) -> i64 {
        ((self.count_word as i64) >> 3_i64) & 7_i64
    }
    pub fn n_cell(&self) -> i64 {
        ((self.count_word as i64) >> 6_i64) & 31_i64
    }
    pub fn count_word_hi21(&self) -> i64 {
        (self.count_word as i64) >> 11_i64
    }
}

impl crate::rt::Dump for V10V20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"count_word\":");
        crate::rt::Dump::dump(&self.count_word, o);
        o.push_str(",\"black_cell_pcis\":");
        crate::rt::Dump::dump(&self.black_cell_pcis, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"pbch\":");
        crate::rt::Dump::dump(&self.pbch, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"band_index\":");
        crate::rt::Dump::dump(&self.band_index(), o);
        o.push_str(",\"tdd\":");
        crate::rt::Dump::dump(&self.tdd(), o);
        o.push_str(",\"acq_failed\":");
        crate::rt::Dump::dump(&self.acq_failed(), o);
        o.push_str(",\"header_raw\":");
        crate::rt::Dump::dump(&self.header_raw(), o);
        o.push_str(",\"n_black\":");
        crate::rt::Dump::dump(&self.n_black(), o);
        o.push_str(",\"n_pbch\":");
        crate::rt::Dump::dump(&self.n_pbch(), o);
        o.push_str(",\"n_cell\":");
        crate::rt::Dump::dump(&self.n_cell(), o);
        o.push_str(",\"count_word_hi21\":");
        crate::rt::Dump::dump(&self.count_word_hi21(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell {
    #[deku(endian = "little")]
    pub search_word: u32,
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(endian = "little")]
    pub freq_offset_raw: i16,
    #[deku(endian = "little")]
    pub word8_raw: u32,
    #[deku(endian = "little")]
    pub energy: u32,
}

impl Cell {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
    pub fn cp_flag(&self) -> i64 {
        ((self.pci_word as i64) >> 9_i64) & 1_i64
    }
    pub fn pci_word_hi6(&self) -> i64 {
        (self.pci_word as i64) >> 10_i64
    }
}

impl crate::rt::Dump for Cell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"search_word\":");
        crate::rt::Dump::dump(&self.search_word, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"freq_offset_raw\":");
        crate::rt::Dump::dump(&self.freq_offset_raw, o);
        o.push_str(",\"word8_raw\":");
        crate::rt::Dump::dump(&self.word8_raw, o);
        o.push_str(",\"energy\":");
        crate::rt::Dump::dump(&self.energy, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"cp_flag\":");
        crate::rt::Dump::dump(&self.cp_flag(), o);
        o.push_str(",\"pci_word_hi6\":");
        crate::rt::Dump::dump(&self.pci_word_hi6(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Pbch {
    #[deku(endian = "little")]
    pub search_word: u32,
    #[deku(endian = "little")]
    pub mib: u32,
    #[deku(endian = "little")]
    pub freq_err: i16,
    #[deku(endian = "little")]
    pub pci_word: u16,
}

impl Pbch {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
    pub fn info_raw(&self) -> i64 {
        ((self.pci_word as i64) >> 9_i64) & 63_i64
    }
    pub fn crc_pass(&self) -> i64 {
        (self.pci_word as i64) >> 15_i64
    }
}

impl crate::rt::Dump for Pbch {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"search_word\":");
        crate::rt::Dump::dump(&self.search_word, o);
        o.push_str(",\"mib\":");
        crate::rt::Dump::dump(&self.mib, o);
        o.push_str(",\"freq_err\":");
        crate::rt::Dump::dump(&self.freq_err, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"info_raw\":");
        crate::rt::Dump::dump(&self.info_raw(), o);
        o.push_str(",\"crc_pass\":");
        crate::rt::Dump::dump(&self.crc_pass(), o);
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
