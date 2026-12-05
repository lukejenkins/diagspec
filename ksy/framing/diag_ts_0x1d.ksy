# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x1D DIAG_TS_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE CLOCK, ASKED FOR DIRECTLY
# ------------------------------
# Nine bytes: the opcode and a u64. That u64 is the SAME clock that
# stamps every 0x10 LOG_F frame's outer header - which makes this frame
# the one thing in a capture that lets you sample the modem's timebase
# without waiting for a log record.
#
# The REQUEST is one byte: `1d`. Nothing to model.
#
# THE IDENTIFICATION IS MEASURED, NOT ASSUMED
# ----------------------------------------------------
# "A u64 after a timestamp opcode is probably a timestamp" is a guess.
# The check that turns it into a finding: compare the value against the
# ts64 of LOG_F frames in the SAME capture.
#
#   0x1D frame (frame index 5)   : 0x010F9636D245A586
#   nearest LOG_F ts64 (idx 1752): 0x010F9636D2A717BB
#   next          (idx 1765)     : 0x010F9636D2B476DA
#
# The top 40 bits are IDENTICAL and the deltas are small and positive in
# capture order. Two independent frame types agreeing to that depth on a
# monotonically advancing value is not a coincidence you can arrange by
# picking the wrong field offset.
#
# THE TICK RATE - AND THE TS64 TRAP
# ------------------------------------------
# Do NOT read this as a flat count of 1.25 ms ticks. The delta above is
# 6,386,229 raw units between two frames a fraction of a second apart;
# at 1.25 ms per unit that would be over two hours. Shift right by 16
# first: 6386229 >> 16 = 97 units, x 1.25 ms = 0.12 s, which is what the
# frame indices say it should be. The low 16 bits are fractional.
#
# This is the same ts64 the DLF file header carries, and it is NOT the
# INNER DIAG frame `log_time`, which is a separate chipset-dependent
# high-frequency counter (~17.24 ns/tick on SDX62). Conflating the two is
# the single most-repeated confusion in this codebase - see diaggrok's
# frame.py.
#
# ⚠️ CENSUS, STATED HONESTLY
# -----------------------------------
# 3 CRC-verified frames, 3 captures, ONE module family - out of 1.7M
# CRC-valid frames across 278 captures. All 3 are 9 bytes. The
# correlation above rests on ONE of them, in the capture that also
# carries LOG_F frames close enough to compare.
#
# Sources of truth: diaggrok's frame.py (the ts64 vs log_time
# distinction).
meta:
  id: diag_ts_0x1d
  title: DIAG - 0x1D TS_F response (the modem timebase)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x1D]
    doc: DIAG_TS_F. The request is this byte alone.
  - id: timestamp
    doc: |
      The modem ts64 - the SAME clock that stamps 0x10 LOG_F outer
      headers and flat-DLF records, verified by direct comparison
      against co-temporal LOG_F frames (see header).

      ⚠️ Upper 48 bits are 1.25 ms units; the low 16 are fractional.
      Reading the whole u64 as 1.25 ms ticks overstates elapsed time by
      a factor of 65536.

      ⚠️ NOT the inner DIAG frame `log_time`, which is a different,
      chipset-dependent, much higher-frequency counter.
    type: u8
