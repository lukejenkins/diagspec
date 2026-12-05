# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""A command line that finds no spec fails instead of reporting success.

The specs are not package data, so an install used outside a clone sees an
empty (or missing) ksy/ directory. A run over "every spec" there has measured
nothing; each command must exit non-zero and say why, not print an empty
result and exit 0.
"""
from __future__ import annotations

import pytest

from diagspec import catalog
from diagspec import check_ksy_profile as ckp
from diagspec import kaitai_emit
from diagspec import ksy_profile as prof
from diagspec import regen
from diagspec import rust_emit


@pytest.fixture
def no_clone(tmp_path, monkeypatch):
    """Point every command at a root with no specs in it."""
    empty = tmp_path / "site-packages"
    (empty / "ksy").mkdir(parents=True)
    monkeypatch.setattr(ckp, "KSY_DIR", empty / "ksy")
    monkeypatch.setattr(kaitai_emit, "KSY_DIR", empty / "ksy")
    monkeypatch.setattr(rust_emit, "KSY_DIR", empty / "ksy")
    monkeypatch.setattr(catalog, "KSY_DIR", empty / "ksy")
    monkeypatch.setattr(regen, "LIB", empty)
    return empty


def _exit_code(fn) -> int:
    with pytest.raises(SystemExit) as e:
        fn()
    return e.value.code


@pytest.mark.parametrize("argv", [[], ["--census"], ["--json"]])
def test_check_profile_refuses_an_empty_spec_set(no_clone, argv, capsys):
    assert _exit_code(lambda: ckp.main(argv)) == prof.NO_SPECS_EXIT
    assert "no .ksy specs" in capsys.readouterr().err


@pytest.mark.parametrize("argv", [["--all"], ["--check"]])
def test_emit_refuses_an_empty_spec_set(no_clone, argv):
    assert _exit_code(lambda: kaitai_emit.main(argv)) == prof.NO_SPECS_EXIT


@pytest.mark.parametrize("argv", [["--all"], ["--check"]])
def test_rust_emit_refuses_an_empty_spec_set(no_clone, argv):
    assert _exit_code(lambda: rust_emit.main(argv)) == prof.NO_SPECS_EXIT


@pytest.mark.parametrize("flag", ["--all", "--framing"])
def test_regen_refuses_an_empty_spec_set(no_clone, flag, monkeypatch):
    monkeypatch.setattr("sys.argv", ["diagspec-regen", flag])
    assert _exit_code(regen.main) == prof.NO_SPECS_EXIT


def test_a_named_spec_still_runs_without_a_clone(no_clone, tmp_path):
    spec = tmp_path / "one.ksy"
    spec.write_text("meta: {id: one, endian: le}\nseq:\n  - {id: a, type: u1}\n")
    assert ckp.main([str(spec)]) == 0


def test_require_specs_passes_a_non_empty_list(tmp_path):
    specs = [tmp_path / "a.ksy"]
    assert prof.require_specs(specs, tmp_path, "t") is specs


@pytest.mark.parametrize("flag", ["--all", "--check"])
def test_catalog_refuses_an_empty_spec_set(no_clone, flag, capsys):
    assert _exit_code(lambda: catalog.main([flag, "--out", str(no_clone / "log-codes.md")])) == prof.NO_SPECS_EXIT
    assert "no .ksy specs" in capsys.readouterr().err
    assert not (no_clone / "log-codes.md").exists()
