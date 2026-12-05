# Vendored: kaitai_struct_cpp_stl_runtime (MIT)

- Upstream: https://github.com/kaitai-io/kaitai_struct_cpp_stl_runtime
- Pinned tag: 0.11
- Resolved commit: c7009877d4b0ca804442e796c996eb4501f3203d
- License: MIT (see ./LICENSE) - safe to carry in-repo, unlike ksc.

Do not hand-edit. To re-vendor, clone upstream at the pinned tag and copy the
five files below plus LICENSE into `kaitai/`. This runtime must match
`kaitai_emit.py::RUNTIME_VERSION` (0.11), which our generated C++ demands
(`#if KAITAI_STRUCT_VERSION < 11000L`), and the ksc version the optional checker
runs. `tests/test_bootstrap_and_runtime.py::test_every_pin_names_one_ksc_release`
checks that every pin agrees. The move from 0.10 to 0.11 changed the five files
below and only the copyright year in LICENSE. A downstream build that keeps
its own copy of this runtime has to move it in the same change.

## Vendored files (kaitai/)

- kaitaistream.h / kaitaistream.cpp - the KaitaiStream reader (bit/byte ops)
- kaitaistruct.h - base struct type
- exceptions.h - validation/consistency exceptions
- custom_decoder.h - custom-process hook interface (unused by our layouts)
