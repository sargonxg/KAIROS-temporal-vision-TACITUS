# Golden path · temporal mock demo

Canonical inspect path for KAIROS. Advantage: [ADVANTAGE.md](ADVANTAGE.md).

```sh
bash scripts/doctor.sh
bash scripts/demo_mock.sh
```

Events and relations are inspectable without a live LLM. Demo artefacts write under temp/`artifacts/` (gitignored) — do not commit generated runs.

## Boundaries

- Live extraction accuracy is not claimed.
- Mock demo is the supported engineering path.
