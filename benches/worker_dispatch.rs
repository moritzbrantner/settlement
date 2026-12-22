//! Economy cost by map size and storage count: `cargo bench --bench worker_dispatch`.
//!
//! Each worker looks for the cheapest storage on every dispatch, so this workload is
//! dominated by that search. The delivered total is printed to show that a change in time
//! did not come from a change in behaviour.

use settlement_game::{
    GridPos, SettlementGame, SettlementMapSpec, SimulationConfig, generate_playable_map,
};
use std::time::Instant;

const SAMPLES: usize = 7;
const WORKERS: usize = 12;
const SIMULATED_SECONDS: f64 = 600.0;

fn settlement(size: i32, storages: usize) -> SettlementGame {
    let spec = SettlementMapSpec {
        seed: 7,
        width: size,
        height: size,
        ..SettlementMapSpec::default()
    };
    let map = generate_playable_map(&spec);
    let mut game = SettlementGame::new(size, size).with_config(SimulationConfig::default());
    map.apply_to_game(&mut game);

    // Spread the buildings over the buildable tiles with a fixed stride.
    let sites: Vec<GridPos> = map
        .terrain
        .iter()
        .filter(|(_, terrain)| terrain.is_buildable())
        .map(|(position, _)| *position)
        .collect();
    let count = WORKERS + storages;
    for index in 0..count {
        let site = sites[(index * 5 % count) * sites.len() / count];
        if index < WORKERS {
            game.add_production_building(site, "food", 1.0, 20.0);
        } else {
            game.add_storage_building(site, 1.0e6);
        }
    }
    game
}

fn main() {
    println!("map      storages   best ms   delivered");
    for size in [24, 48] {
        for storages in [1, 4, 16] {
            let start = settlement(size, storages);
            let mut best = f64::INFINITY;
            let mut delivered = 0.0;
            for _ in 0..SAMPLES {
                let mut game = start.clone();
                let started = Instant::now();
                let result = game.tick_economy(SIMULATED_SECONDS);
                best = best.min(started.elapsed().as_secs_f64() * 1_000.0);
                delivered = result.resources_delivered_to_storage["food"];
            }
            println!("{size}x{size}  {storages:>8}  {best:>8.2}  {delivered:>10.2}");
        }
    }
}
