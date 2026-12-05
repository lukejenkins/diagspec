# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""Put the repository root on sys.path, so `import diagspec` works from a plain
clone as well as from `pip install -e .`."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
