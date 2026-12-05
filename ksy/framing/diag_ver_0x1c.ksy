# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x1C DIAG_DIAG_VER_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE SMALLEST USEFUL FRAME IN THE PROTOCOL
# ------------------------------------------
# Three bytes: the opcode and a u16. This is the version of the DIAG
# PROTOCOL ITSELF - not the firmware (0x7C), not the build dates (0x00).
# It answers "which dialect of DIAG am I talking to", which is the
# question underneath every "why does this opcode return BAD_CMD on this
# part but work on that one".
#
# The REQUEST is one byte: `1c`. Nothing to model.
#
#   Reference frame (cfw3212), CRC stripped:  1c 08 00   ->  version 8
#
# ⚠️ CENSUS, STATED HONESTLY
# -----------------------------------
# 3 CRC-verified frames, 3 captures, ONE module family - out of 1.7M
# CRC-valid frames across 278 captures. All 3 report version 8.
#
# `version` is deliberately NOT constrained to 8. A different DIAG
# protocol version is the entire reason this field exists; pinning it to
# the one value a single module family happens to report would make the
# parser reject exactly the frames it was built to identify.
#
# Sources of truth: diaggrok's hdlc.py::OPCODE_NAMES, and a corpus
# census of the identity opcodes.
meta:
  id: diag_ver_0x1c
  title: DIAG - 0x1C DIAG_VER_F response (the protocol version)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x1C]
    doc: DIAG_DIAG_VER_F. The request is this byte alone.
  - id: version
    doc: |
      DIAG protocol version. Observed 8 on every corpus frame (3 frames,
      one module family) - recorded as an observation, NOT enforced as an
      invariant. See the census note in the header.
    type: u2
