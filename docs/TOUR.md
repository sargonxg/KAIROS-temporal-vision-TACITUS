# Tour: Temporal analysis for policy/institutional text

Verified orientation path for engineers. This repository pins Rust via `rust-toolchain.toml` (currently 1.95.0). Install that toolchain before the build commands below.

## 1. Clone and enter

```sh
git clone https://github.com/sargonxg/KAIROS-temporal-vision-TACITUS.git
cd KAIROS-temporal-vision-TACITUS
```

## 2. Read the contract first

- `README.md` — purpose, boundaries, and non-claims
- `CITATION.cff` — how to cite
- `SECURITY.md` / `SUPPORT.md` — reporting paths

## 3. Check the pinned toolchain

```sh
bash scripts/doctor.sh
```

`scripts/doctor.sh` compares active `rustc`/`cargo` (and listed components) to `rust-toolchain.toml`. Follow its next-step lines before building.

## 4. Build/test when the pinned toolchain is available

```sh
rustup show
cargo test --workspace
```

If `rustup` cannot install the pinned toolchain in your environment, treat that as an environment constraint, not a repository defect. Prefer CI once Actions is intentionally enabled for publish-safe workflows.

## 5. Policy-engineer advantage (<10 minutes)

```sh
bash scripts/demo_mock.sh
```

Produces a compact JSON receipt under `artifacts/mock-receipt.json` from the deterministic mock pipeline (no API key). Read [ADVANTAGE.md](ADVANTAGE.md) for what the counts mean and what they do not prove.

## 6. What to inspect next

Use the README architecture/docs index. Do not treat example outputs as production-ready conclusions without review receipts where the project defines them.
