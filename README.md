# Settlement

A deterministic simulation of a small farming settlement: optimize production and transport by day, survive organized raids by night. It is a prototype for testing and balancing the rules, with a separate browser prototype for layouts.

[`DESIGN.md`](DESIGN.md) describes the game, its systems and its known gaps.

## Run

```sh
cargo test                              # the simulation and map generation
cargo bench --bench worker_dispatch     # cost of assigning workers

cd visualization
bun install
bun run dev                             # the browser prototype
```

## Use the simulation

`settlement_game` exposes `SettlementGame` and `SimulationConfig`. `generate_playable_map` creates a map from a `SettlementMapSpec`, and `validate_playable_map` reports whether it can be played. `tests/prototype.rs` shows complete day and raid cycles.
