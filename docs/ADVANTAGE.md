# Advantage: KAIROS for a policy engineer

**What you get:** long policy/institutional text becomes an inspectable temporal graph — dated events, actors, commitments with status, friction signals, episodes, and Allen-13 relations — instead of an undated prose summary that collapses sequence and overlap.

**What you do not get:** proof of causation, legal conclusions, or production decision authority. Mock mode is deterministic scaffolding for inspection; Gemini/Ollama paths still need human review against source spans.

## Verify in under 10 minutes

```sh
bash scripts/doctor.sh
bash scripts/demo_mock.sh
```

`scripts/demo_mock.sh` checks the pinned Rust toolchain, runs the mock pipeline on `examples/demo-text.md`, and writes a compact JSON receipt to `artifacts/mock-receipt.json` (also printed to stdout). Confirm:

- `provider` is `mock` and `schema_version` is `kairos.analysis.v1`
- non-zero counts for dates, events, commitments, episodes, and relations
- `non_trivial_relations` ≥ 1 (overlap/during/etc., not only before/after)

Optional deeper check (same fixture, full assertions):

```sh
cargo test -p kairos-core --test integration mock_pipeline_returns_temporal_structure -- --nocapture
```

Optional UI: `KAIROS_LLM=mock cargo run --release --bin kairos-server` then open the local workbench.

See also: [TOUR.md](TOUR.md), [CAPABILITY_MAP.md](CAPABILITY_MAP.md).
