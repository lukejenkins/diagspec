# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""One record through all three generated legs: Python, C++ and Rust.

The smoke spec is a length-prefixed byte array, and its fixture is six bytes:
version 1, count 3, values aa bb cc. Each leg must read the same tree. The C++
leg needs a C++11 compiler and the Rust leg needs cargo; each skips without it.
"""
from __future__ import annotations

import importlib.util
import json
import re
import shutil
import subprocess
import textwrap

import pytest

from diagspec import kaitai_emit as ke
from diagspec import rust_emit as rs

FIXTURE = bytes([0x01, 0x03, 0x00, 0xAA, 0xBB, 0xCC])
EXPECTED = {"version": 1, "count": 3, "values": [0xAA, 0xBB, 0xCC]}
RUNTIME = ke.LIB / "runtime" / "cpp"
CXX = shutil.which("c++") or shutil.which("g++") or shutil.which("clang++")


def test_python_leg():
    pytest.importorskip("kaitaistruct")
    spec = importlib.util.spec_from_file_location("diag_smoke", ke.GEN_PY / "diag_smoke.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    rec = mod.DiagSmoke.from_bytes(FIXTURE)
    assert {"version": rec.version, "count": rec.count, "values": list(rec.values)} == EXPECTED


@pytest.mark.skipif(CXX is None, reason="no C++ compiler")
def test_cpp_leg(tmp_path):
    main = tmp_path / "main.cpp"
    main.write_text(textwrap.dedent("""
        #include "diag_smoke.h"
        #include <cstdio>
        #include <sstream>
        int main() {
            std::string raw("\\x01\\x03\\x00\\xaa\\xbb\\xcc", 6);
            std::istringstream is(raw);
            kaitai::kstream ks(&is);
            diag_smoke_t r(&ks);
            std::printf("{\\"version\\": %u, \\"count\\": %u, \\"values\\": [",
                        (unsigned) r.version(), (unsigned) r.count());
            for (size_t i = 0; i < r.values()->size(); i++)
                std::printf("%s%u", i ? ", " : "", (unsigned) r.values()->at(i));
            std::printf("]}\\n");
            return 0;
        }
    """))
    exe = tmp_path / "smoke"
    subprocess.run([CXX, "-std=c++11", "-DKS_STR_ENCODING_NONE", f"-I{RUNTIME}", f"-I{ke.GEN_CPP}",
                    str(main), str(ke.GEN_CPP / "diag_smoke.cpp"),
                    str(RUNTIME / "kaitai" / "kaitaistream.cpp"), "-o", str(exe)],
                   check=True, capture_output=True, text=True)
    out = subprocess.run([str(exe)], check=True, capture_output=True, text=True).stdout
    assert json.loads(out) == EXPECTED


@pytest.mark.skipif(shutil.which("cargo") is None, reason="cargo not installed")
def test_rust_leg(tmp_path):
    fixture = tmp_path / "smoke.bin"
    fixture.write_bytes(FIXTURE)
    r = subprocess.run(["cargo", "run", "--quiet", "--release", "--bin", "dump", "--",
                        "diag_smoke", str(fixture)],
                       cwd=rs.OUT_DIR, capture_output=True, text=True, timeout=900)
    assert r.returncode == 0, r.stderr[-2000:]
    assert json.loads(r.stdout.strip().splitlines()[-1]) == EXPECTED


@pytest.mark.skipif(shutil.which("cargo") is None, reason="cargo not installed")
def test_cargo_test_runs_the_smoke_record():
    """A Rust-only user's `cargo test` reads the same record, and runs at least one test."""
    r = subprocess.run(["cargo", "test", "--release", "--test", "smoke"],
                       cwd=rs.OUT_DIR, capture_output=True, text=True, timeout=900)
    assert r.returncode == 0, (r.stdout + r.stderr)[-2000:]
    passed = re.search(r"test result: ok\. (\d+) passed", r.stdout)
    assert passed and int(passed.group(1)) >= 1, r.stdout[-2000:]
