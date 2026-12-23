# Settlement

Deterministic simulation of a farming settlement that works by day and is raided at night. It is a prototype for balancing, not a finished game. `DESIGN.md` describes the rules.

## Boundaries

- The Rust crate `settlement_game` owns the game. `SettlementGame` and `SimulationConfig` are its interface; the modules behind `src/lib.rs` are private.
- The same configuration and input give the same result. No wall clock, no unseeded randomness.
- Path finding comes from `farm-nav`, pinned to a commit. `src/pathing.rs` adapts it.
- `visualization/` is a separate browser prototype in TypeScript with its own state. It does not run the Rust simulation, so it proves nothing about the rules.
- Balance values belong in `SimulationConfig` or the building and raid definitions.

## Checks

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`. In `visualization/`: `bun install --frozen-lockfile` and `bun run build`.
