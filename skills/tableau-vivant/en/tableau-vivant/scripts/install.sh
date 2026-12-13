#!/usr/bin/env bash
# Installs what the engine needs. Run once per environment, before anything else.
# The body model (anny) is installed without its optional GPU dependency.
set -euo pipefail
# Installs into the Python environment that is active when this script runs.
# Where to install is the caller's decision (see step 0 of SKILL.md); pip reads its PIP_* environment variables as usual.
PIP="python3 -m pip install --quiet"
HERE="$(cd "$(dirname "$0")" && pwd)"
python3 -c "import torch" 2>/dev/null || $PIP torch --index-url https://download.pytorch.org/whl/cpu || $PIP torch
$PIP -r "$HERE/requirements.txt"
$PIP --no-deps "anny==0.6.1"
python3 - <<'PY'
import time, warnings
warnings.filterwarnings("ignore")
start = time.time()
import anny
anny.Anny(rig="makehuman", topology="anny-full", local_changes="default", facial_actions="all", phenotypes="all")
print(f"body model ready in {time.time() - start:.0f}s (cached for later runs)")
PY
