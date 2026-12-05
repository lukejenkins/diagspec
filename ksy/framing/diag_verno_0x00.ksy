# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x00 DIAG_VERNO_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE ANCHOR PROBE
# ----------------
# This is the first thing this repo sends at a capture. diaggulp
# fires a DIAG_VERNO_F request as its `--anchor` frame precisely because
# the response is unmistakable: a fixed 55-byte reply full of ASCII build
# dates. If it comes back, the DM port is alive, the framing is right,
# and the CRC variant is right - three things confirmed by one exchange.
# If it times out, nothing later in the session is worth debugging yet.
#
# The REQUEST is one byte: `00`. There is nothing to model, so this file
# models only the response and says so rather than inventing a request
# type that would be an empty `seq`.
#
# WHERE THIS LAYOUT COMES FROM
# ----------------------------
# Derived from corpus bytes, and the derivation is self-confirming: the
# field walk below sums to EXACTLY 55, which is the only observed size,
# and every string field lands on well-formed ASCII with no straddling.
# A wrong split would put a date boundary mid-digit.
#
#   Reference frame (cfw3212 CFW3212 USC_1.1.99.0), CRC stripped:
#
#     00
#     "May 13 2023"   comp_date  11
#     "01:59:10"      comp_time   8
#     "Apr 21 2023"   rel_date   11
#     "16:00:00"      rel_time    8
#     "olympic."      ver_dir     8
#     00 00 ff 64 00 00 01 99                  8
#                                             --
#                                             55
#
# The dates are NOT NUL-terminated and NOT padded - they are fixed-width
# fields written to their exact length. Reading them as `strz` overruns
# into the next field; that is the trap this layout removes.
#
# ⚠️ CENSUS, STATED HONESTLY
# -----------------------------------
# 6 CRC-verified frames, 4 captures, 2 module families - out of 1.7M
# CRC-valid frames swept across 278 captures. This opcode is RARE:
# it appears once per capture session, at the head, if the capture tool
# bothered to probe. All 6 are 55 bytes.
#
# SIZE INVARIANCE IS NOT FORMAT INVARIANCE. Six frames agreeing on a
# length says nothing about whether a different firmware build ships a
# different 55-byte layout. There is no version field here to gate on -
# which is itself worth knowing, and is why the trailing 8 bytes are
# modelled as named scalars whose SEMANTICS are labelled unverified
# rather than as a decoded block.
#
# ⛔ DO NOT trust `ver_dir` as a product identifier. "olympic." is a
# vendor-internal build-directory codename, not a model. The thing you
# actually want - the marketing build id - is in 0x7C EXT_BUILD_ID_F.
#
# Sources of truth: diaggulp (the anchor-frame probe) and diaggrok's
# hdlc.py::OPCODE_NAMES.
meta:
  id: diag_verno_0x00
  title: DIAG - 0x00 VERNO_F response (the anchor probe)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x00]
    doc: DIAG_VERNO_F. The request is this byte alone, with no body.
  - id: comp_date
    doc: |
      Firmware compile date, e.g. "May 13 2023". FIXED 11 bytes, NOT
      NUL-terminated - this is `__DATE__` written straight out, which is
      why it is always exactly 11 characters ("May  1 2023" pads the day
      with a space rather than shortening).
    size: 11
    type: str
    encoding: ASCII
  - id: comp_time
    doc: Firmware compile time, "HH:MM:SS". Fixed 8 bytes, `__TIME__`.
    size: 8
    type: str
    encoding: ASCII
  - id: rel_date
    doc: |
      Release date, same fixed 11-byte form. Observed EARLIER than
      comp_date on the reference (Apr 21 vs May 13), so these are two
      independent dates, not a duplicated one.
    size: 11
    type: str
    encoding: ASCII
  - id: rel_time
    doc: Release time, "HH:MM:SS". Fixed 8 bytes.
    size: 8
    type: str
    encoding: ASCII
  - id: ver_dir
    doc: |
      Vendor-internal build-directory codename, fixed 8 bytes -
      observed "olympic." on the reference. ⛔ NOT a product or model
      name. For the build id an operator would recognize, read 0x7C
      DIAG_EXT_BUILD_ID_F instead.
    size: 8
    type: str
    encoding: ASCII
  - id: scm
    doc: ⚠️ Name from the classic DIAG field order; semantics unverified here.
    type: u1
  - id: mob_cai_rev
    doc: ⚠️ Name from the classic DIAG field order; semantics unverified here.
    type: u1
  - id: mob_model
    doc: |
      ⚠️ Observed 0xFF on the reference. A 0xFF here reads as "not set"
      rather than as model 255 - do not use it to identify hardware.
    type: u1
  - id: mob_firm_rev
    doc: ⚠️ Observed 100 (0x0064). Semantics unverified.
    type: u2
  - id: slot_cycle_index
    doc: ⚠️ Observed 0. Semantics unverified.
    type: u1
  - id: hw_maj
    doc: ⚠️ Observed 1. Semantics unverified.
    type: u1
  - id: hw_min
    doc: |
      ⚠️ Observed 0x99. Semantics unverified.

      This byte and `hw_maj` could equally be one u16 (0x9901). Six
      frames from two module families cannot distinguish those readings,
      so the split is the conventional one and is flagged rather than
      asserted.
    type: u1
