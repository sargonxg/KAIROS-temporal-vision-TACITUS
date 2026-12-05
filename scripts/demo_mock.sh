#!/usr/bin/env bash
# Doctor + deterministic mock pipeline receipt for TACITUS / policy-engineer inspection.
# Usage: bash scripts/demo_mock.sh
# Optional: OUT=artifacts/custom.json bash scripts/demo_mock.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

OUT="${OUT:-artifacts/mock-receipt.json}"

echo "=== KAIROS demo_mock ==="
echo "repository: $ROOT"
echo

bash scripts/doctor.sh
echo

mkdir -p "$(dirname "$OUT")"
echo "Running deterministic mock analysis (no API key)…"
cargo run -p kairos-core --example mock_receipt -- "$OUT"

echo
echo "=== success receipt ==="
echo "ok=true"
echo "provider=mock"
echo "receipt=$OUT"
echo "advantage=dated events/commitments/Allen relations retained (not flattened)"
echo "next: open $OUT or run: cargo test -p kairos-core --test integration mock_pipeline -- --nocapture"
exit 0
