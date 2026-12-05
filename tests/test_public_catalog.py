# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""The generated catalog (generated/log-codes.md): one row per log code with the
versions its spec decodes, built from the specs and never edited by hand."""
from __future__ import annotations

import pytest
import yaml

from diagspec import catalog
from diagspec import ksy_profile as prof


def _specs():
    return sorted(catalog.KSY_DIR.glob("diag_0x*.ksy"))


def test_committed_catalog_is_fresh():
    assert catalog.OUT.read_text() == catalog.render(), "run diagspec-catalog --all"


def test_every_log_code_has_a_row_with_its_versions():
    text = catalog.render()
    for path in _specs():
        spec = yaml.safe_load(path.read_text())
        code = "0x" + path.stem.removeprefix("diag_0x").upper()
        row = next((ln for ln in text.splitlines() if ln.startswith(f"| {code} ")), None)
        assert row, code
        assert f"](../ksy/{path.name})" in row, code
        for v in prof.version_pin(spec)["versions"]:
            assert f"`0x{v:02x}`" in row, (code, v)


def test_a_spec_with_no_version_field_says_so():
    row = next(ln for ln in catalog.render().splitlines() if ln.startswith("| 0x512F "))
    assert "single layout" in row


def test_framing_specs_are_listed_apart_and_the_smoke_spec_is_not():
    text = catalog.render()
    head, _, framing = text.partition("## Framing")
    assert framing, "no framing section"
    assert "(../ksy/framing/diag_hdlc_frame.ksy)" in framing
    assert "framing/" not in head
    assert "_smoke" not in text


def test_readme_totals_are_current_and_count_the_specs():
    readme = catalog.readme_path().read_text()
    assert readme == catalog.render_readme(readme), "run diagspec-catalog --all"
    specs = _specs()
    versions = [prof.version_pin(yaml.safe_load(p.read_text()))["versions"] for p in specs]
    t = catalog.totals()
    assert (t.codes, t.versions, t.single) == (len(specs), sum(map(len, versions)),
                                               sum(1 for v in versions if not v))
    assert f"**{t.codes} log codes and {t.versions} log code versions**" in readme


def test_check_mode_fails_on_a_stale_catalog_or_readme(tmp_path):
    out, readme = tmp_path / "log-codes.md", tmp_path / "README.md"
    out.write_text("old\n")
    readme.write_text(f"# x\n{catalog.README_START}\nold totals\n{catalog.README_END}\nrest\n")
    args = ["--out", str(out), "--readme", str(readme)]
    assert catalog.main(["--check", *args]) == 1
    assert catalog.main(["--all", *args]) == 0
    assert catalog.main(["--check", *args]) == 0
    assert readme.read_text().endswith(f"{catalog.README_END}\nrest\n")
    assert "old totals" not in readme.read_text()


def test_a_readme_without_the_totals_block_is_refused():
    with pytest.raises(ValueError):
        catalog.render_readme("# no block here\n")
