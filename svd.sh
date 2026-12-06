#!/bin/bash
set -euo pipefail

rm -rf src/
svdtools patch XMC4100.yaml
svd2rust -i XMC4100.svd.patched --ident-formats-theme legacy
mkdir src
form -i lib.rs -o src/
cargo fmt
rm -f lib.rs XMC4100.svd.patched
