# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x7C DIAG_EXT_BUILD_ID_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE ONE THAT ACTUALLY NAMES THE FIRMWARE
# -----------------------------------------
# 0x00 VERNO_F gives you compile dates and a vendor build-directory
# codename ("olympic."). This opcode gives you the string an operator
# would recognize - on the reference capture, "RG520NNADAR03A03M4G",
# which is the Quectel firmware revision you would read back over AT as
# AT+QGMR. If you need to know WHICH build produced a capture (and you
# do, because the QSHRINK4 qdb must be build-matched to resolve 0x99 /
# 0x9D messages), this is the frame that tells you.
#
# The REQUEST is one byte: `7c`. Nothing to model.
#
# WHERE THIS LAYOUT COMES FROM
# ----------------------------
# Derived from corpus bytes. The derivation is self-confirming in the
# strongest available way for a string-bearing frame: the two NUL-
# terminated strings walk to EXACTLY the end of the body with nothing
# left over, and the first one is a legible firmware id.
#
#   Reference frame (cfw3212), CRC stripped, 33 bytes:
#
#     7c
#     01 00 00                       reserved[3]
#     91 19 00 00                    u32 = 0x1991
#     4e 01 00 00                    u32 = 0x014E
#     "RG520NNADAR03A03M4G" 00       build_id  (20 incl. NUL)
#     00                             model_string (empty, just its NUL)
#                                    --
#                                    33
#
# 1 + 3 + 4 + 4 + 20 + 1 = 33. The closure is the evidence: a wrong
# field split leaves a remainder or eats into the string.
#
# ⚠️ THE SECOND STRING IS EMPTY, NOT ABSENT. `model_string` is present
# and zero-length on every observed frame. A parser that stops after
# `build_id` appears to work and silently drops a field - which is
# exactly the kind of thing that only surfaces on the first device that
# populates it.
#
# ⚠️ CENSUS, STATED HONESTLY
# -----------------------------------
# 3 CRC-verified frames, 3 captures, ONE module family - out of 1.7M
# CRC-valid frames swept across 278 captures. All 3 are 33 bytes, and
# all 3 carry the same build id, because they are the same device tree.
#
# That is a THIN base. The string fields are safe (they are self-
# delimiting and legible). The two u32s are NOT: three frames from one
# family cannot tell a constant from a coincidence, and both are left
# named-but-unverified below rather than given meanings they have not
# earned.
#
# Sources of truth: diaggrok's hdlc.py::OPCODE_NAMES, and a corpus
# census of the identity opcodes.
meta:
  id: diag_ext_build_id_0x7c
  title: DIAG - 0x7C EXT_BUILD_ID_F response (the firmware id)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x7C]
    doc: DIAG_EXT_BUILD_ID_F. The request is this byte alone.
  - id: reserved
    doc: |
      ⚠️ Observed `01 00 00`. The leading 0x01 is plausibly a version or
      a sub-command echo, but with three same-family frames there is no
      way to tell it from a constant, so it is not split out.
    size: 3
  - id: msm_hw_version
    doc: ⚠️ Observed 0x1991. Name is conventional; value unverified.
    type: u4
  - id: mobile_model_id
    doc: ⚠️ Observed 0x014E. Name is conventional; value unverified.
    type: u4
  - id: build_id
    doc: |
      NUL-terminated firmware build id - the string an operator
      recognizes. Observed "RG520NNADAR03A03M4G", which matches what the
      same module reports over AT as AT+QGMR.

      This is the field that matters for qdb selection: the QSHRINK4
      symbol database must be build-matched to resolve 0x99 / 0x9D
      hashed messages, and this names the build.
    type: strz
    encoding: ASCII
  - id: model_string
    doc: |
      Second NUL-terminated string. EMPTY on every observed frame - but
      present. Do not stop the walk after `build_id`; a parser that does
      looks correct until the first device that populates this.
    type: strz
    encoding: ASCII
