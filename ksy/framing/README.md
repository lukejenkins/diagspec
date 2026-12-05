# `ksy/framing/` — the DIAG framing tier

Kaitai Struct layouts for DIAG **containers and opcodes** — everything *above*
a log code's payload. The sibling `ksy/*.ksy` files model one log code each and
start at byte 0 of `payload[]`; these model how you get to that byte.

## The layers

```
diag_qmdl2_file.ksy    u32 len + QSHRINK4 binding header, then...
diag_hdlc_stream.ksy   0x7E-delimited escaped frames        <- frame boundaries
    [ unescape: 7D xx -> xx ^ 0x20 ]                        <- host code, NOT Kaitai
    [ strip trailing 2-byte CRC-16 ]                        <- host code
diag_hdlc_frame.ksy    opcode dispatch                      <- THE top-level file
    -> log_f_body.payload                                   <- seam to ksy/diag_0x<code>.ksy

diag_dlf_file.ksy      the already-deframed alternative container
```

Kaitai is a declarative *layout* language and cannot run a byte-substitution
pass before parsing, so un-escaping is necessarily host-side. That is the one
step in the chain no `.ksy` can own.

## Files

| File | Models |
|---|---|
| `diag_hdlc_stream.ksy` | A raw-HDLC capture: frame boundaries only |
| `diag_hdlc_frame.ksy` | **One unescaped frame — the full opcode zoo, self-contained** |
| `diag_dlf_file.ksy` | Flat DLF record file |
| `diag_qmdl2_file.ksy` | QMDL2: binding header + ordinary HDLC stream |
| `diag_log_f.ksy` | `0x10` LOG_F — carries every binary log record |
| `diag_multi_radio_0x98.ksy` | `0x98` routing wrapper — **the 0%-coverage trap** |
| `diag_subsys_v2_0x80.ksy` | `0x80` QShrink4 batch — and the *other* trap |
| `diag_secure_log_0x9e.ksy` | `0x9E` secure log — cleartext envelope, keyed body |
| `diag_ext_msg_0x79.ksy` | `0x79` plaintext F3 — self-decoding, no DB needed |
| `diag_qsr4_terse_0x99.ksy` | `0x99` QSR4 hashed F3 |
| `diag_qsr_terse_0x92.ksy` | `0x92` legacy hashed F3 |
| `diag_qsh_trace_0x9d.ksy` | `0x9D` QSH health trace |
| `diag_event_report_0x60.ksy` | `0x60` EVENT_REPORT_F — **the third data channel** |
| `diag_log_config_0x73.ksy` | `0x73` LOG_CONFIG_F — arms the log mask |
| `diag_ext_msg_config_0x7d.ksy` | `0x7D` EXT_MSG_CONFIG_F — arms the F3 mask |

## The control opcodes

The last three rows are different in kind from the rest: they are not log data,
they are **request/response control traffic**. Two of them are what makes a
capture work at all — nothing flows until `0x73` arms the log mask and `0x7D`
arms the F3 mask — and `0x60` carries an event stream that was previously
invisible to this repo.

Two things to know before opening them:

* **`0x73` and `0x7D` take a `params: is_response` argument.** Request and
  response differ by one word at the same offset, with nothing in the bytes to
  tell them apart, so direction is something the *reader* supplies from what
  the capture recorded. Both parses succeed; only one is true. That is also why
  these two are **not** dispatched from `diag_hdlc_frame.ksy` — see its
  `opaque_body` doc for the reasoning. `0x60` needs no parameter (its two
  directions differ in length) and **is** dispatched there.

* **The request and response directions have different provenance.** Requests
  are grounded in the shipping senders (diaggulp,
  `diagmunge.diag_cmd`) and the tests parse those builders' real output.
  Responses are fitted against CRC-verified corpus frames. Each file grades its
  own fields, and two `0x7D` sub-commands are explicitly flagged
  hardware-unverified — don't flatten that distinction.

## Input contract

Every per-opcode file expects **one unescaped, CRC-STRIPPED frame starting at
the opcode byte** — exactly the `body` that `diaggrok.hdlc._process_frame` hands
its extractors. `diag_hdlc_frame.ksy` is the one exception: it expects the CRC
still attached, because it models the trailer.

Feeding a still-escaped frame produces silent garbage after the first escape
sequence. The test fixtures do the unescape before parsing.

## Rules that apply here

* **Not subject to one-code-per-`.ksy`.** These are not log codes.
  The one-code-per-file checker (`check_ksy_one_code`) exempts this directory
  explicitly, via `KSY_FRAMING_REL`. Do not rename these to `diag_0x<code>.ksy`
  and do not move them up a directory. The exemption has to be *declared*
  rather than inferred from the non-recursive glob (the checker's `--staged`
  mode matches path prefixes recursively, so a subdirectory is not
  self-exempting).
* **Still exactly one top-level `meta:` per file, `meta.id` == filename stem.**
  Pinned by `tests/test_framing_ksy.py`.
* **No `meta/imports`.** Copy the stanza instead, so ksv / ksdump / the Web IDE
  work with one file and no import path — the same copy-don't-merge discipline
  the per-code tier follows.
* **Layout only.** Semantics (QDB lookups, decryption, ASN.1) are out of scope
  by construction, and several of them are permanently out of scope by key.

## Workflow

Regenerate this tier with `regen.py --framing` (writes `generated/{py,cpp}`).

The layouts are checked, not merely compiled: the generated parsers and the
reference walker (`diaggrok.hdlc` / `diaggrok.dlf`) run over the same
synthesized bytes and must produce identical `(log_code, ts64, payload)`
tuples. A `.ksy` that parses cleanly but disagrees with the walker is a bug.
