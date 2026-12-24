<h1 align="center">Run Cost Ceiling Checker</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache-2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Computes the worst-case dollar cost of one agent run from its declared limits, before anything runs, and fails a build when that bound is above your ceiling.</strong></p>

---

## What it does

You declare the limits of each agent in a run (steps, context tokens, output tokens, retries, copies, and optionally how fast the conversation grows) and you supply your own price table. The tool does whole-number arithmetic, shows every formula, and exits with `1` when the bound is above the ceiling.

It does **not** replay recorded traces (free tools already do that), does not enforce anything in a running agent, does not fetch prices, and does not predict the typical cost. **The bound holds only if your agent really enforces the declared limits.**

## Quick start

```
cargo build --release
cd conformance/inputs
../../target/release/run_cost_ceiling_checker bound --limits fifty_steps.json --prices prices.json --ceiling_dollars 2 --output_format text
```

With the made-up test prices this prints a bound of 2.65 dollars (10.10 if every step carried the full context) and exits with `1`.

## Commands

```
run_cost_ceiling_checker bound --limits limits.json --prices prices.json --ceiling_dollars 5
run_cost_ceiling_checker validate --prices prices.json [--limits limits.json]
```

Both accept `--output_format json|text` and `--out LOCATION`.

| Exit code | Meaning |
|---|---|
| 0 | bound at or below the ceiling, or files valid |
| 1 | bound above the ceiling |
| 2 | configuration or schema error, including a model with no price |
| 3 | unreadable input or unwritable output |
| 4 | internal error |

## Input files

Limits (`schemas/run_limits.schema.json`):

```json
{"run_name": "support_agent", "stages": [
  {"stage_name": "worker", "model": "example_small", "max_steps": 50,
   "max_context_tokens": 200000, "max_output_tokens": 1000,
   "first_step_input_tokens": 2000, "max_growth_tokens_per_step": 2000}
]}
```

Prices (`schemas/price_table.schema.json`). These numbers are made up; enter your own.

```json
{"price_table_date": "2026-12-01", "currency": "USD", "models": [
  {"model": "example_small", "input_dollars_per_million_tokens": "1.00", "output_dollars_per_million_tokens": "2.00"}
]}
```

Unknown fields, duplicate keys, and files over 1 MiB are refused. If your provider charges more above some context size, enter the higher price.

## The formula

For each stage: `instances x attempts x sum over steps of (input tokens x input price + max output tokens x output price)`. Input tokens at step `i` are `max_context_tokens`, or, with growth declared, `min(max_context_tokens, first + (i - 1) x growth)`. A cache write price, if given and higher, replaces the input price.

## Cloud storage (optional)

Build with `--features cloud_storage` to use `gs://`, `s3://` and `abfss://` locations. The default build is local only.

| Platform | Status |
|---|---|
| Local files | tested |
| Amazon S3 | read and write tested against the moto emulator only |
| Azure Blob Storage | read and write tested against the Azurite emulator only |
| Google Cloud Storage | read tested against fake-gcs-server only; **writing untested** |

No real cloud was contacted. `STORAGE_EMULATOR_HOST` is for local emulators only; never set it with real data.

## Tests

`cargo test` runs 19 tests. `EMULATOR_TESTS=1 cargo test --all-features` runs 23, three of which need the emulators on localhost. Measured on one Linux machine; macOS and Windows are untested.

## Related tools

Looking for the cost of runs that already happened? See for example [agent-cost-meter](https://github.com/oguzhanbalim/agent-cost-meter) and [agent-cost-replay](https://github.com/Terru03/agent-cost-replay).

## Documents

The design documents are in `docs/`, the paper in `paper/`, and the governing rules in `CONSTITUTION.md`. Licence: Apache-2.0.
