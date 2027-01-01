# Changelog

## 0.1.0 — unpublished candidate

- Exact diff of the named G-code subset.
- Pre-registered kills K1–K5. Frozen K2 required exactly one record and
  missed: the line-4 endpoint edit also moved the line-5 arc centre.
  That negative is preserved in `PRE-REGISTRATION-v1.md`.
- Corrected freeze models centre propagation. K2 expects the line-4
  endpoint change and the line-5 centre change. K6 and K7 cover I/J
  edits with an unchanged start.
- Crate source was not changed to hide propagation.
- `publish = false`.
