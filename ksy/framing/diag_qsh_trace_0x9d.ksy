# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x9D DIAG_QSH_TRACE_PAYLOAD_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# QSH (health telemetry): periodic thermal, CPU, NPA and
# resource telemetry. Structurally an F3 cousin - a u32 printf
# hash into the build's QDB plus packed args - on its own 16-byte header
# shape rather than the `msg_ext_type` one that 0x79 and 0x99 share.
#
# WHY IT MATTERS OUT OF PROPORTION TO ITS CONTENT
# -----------------------------------------------
# SHEER VOLUME. 0x9D is roughly 78% of frames in the cfw3212 QMDL2
# reference capture. If you are budgeting capture storage, or wondering
# why a "GNSS capture" is 44 MB, this is usually the answer.
#
# It is also the accidental villain of the QMDL2 story. The byte triple
# `10 5f 02` that was believed for years to mark a proprietary "QMDL2 v2
# sub-record" occurs coincidentally inside 0x9D payloads - and because
# 0x9D dominates the frame count, the coincidence occurred often enough
# to look like structure. Scanning ESCAPED bytes for it produced 394k
# phantom "sub-records"; proper deframing dissolved every one of them
# (see diag_qmdl2_file.ksy).
#
# The transferable lesson: a byte pattern counted on an un-deframed
# stream is not evidence of structure. High-frequency opcodes make
# coincidences look like magic numbers.
#
# Source of truth: diaggrok's qsr4.py
# (_QSH_TRACE_HEADER = "<BBHHHII", 16 bytes; hash offset-spike pinned at
# 12).
meta:
  id: diag_qsh_trace_0x9d
  title: DIAG - 0x9D QSH_TRACE_PAYLOAD_F (QSH health telemetry)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x9d]
  - id: subtype
    type: u1
  - id: unknown_02
    type: u2
  - id: unknown_04
    type: u2
  - id: marker
    type: u2
  - id: timestamp
    type: u4
  - id: hash
    doc: |
      u32 QDB (Qtrace-section) printf hash - offset-pinned at 12 by an
      offset-spike analysis, not assumed. Same identity-without-text role
      as the 0x99 and 0x92 hashes.
    type: u4
  - id: payload
    doc: Packed arguments for the hashed format string.
    size-eos: true
