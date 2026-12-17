//! 集成自测：双实例确定性、活跃格上限欠账（elem_backlog）、全系统无越界。

use weather_elem_bench::bench;
use weather_elem_bench::hazard::HazardKind;
use weather_elem_bench::sim::Sim;
use weather_elem_bench::weather::WeatherKind;

fn build(seed: u64, w: u32, h: u32) -> Sim {
    let mut sim = Sim::new(seed, w, h);
    bench::populate_dense(&mut sim.elems, seed, 2048);
    let kinds = [
        WeatherKind::Rain,
        WeatherKind::Thunderstorm,
        WeatherKind::Drought,
        WeatherKind::Snow,
    ];
    for (i, k) in kinds.iter().enumerate() {
        sim.weather.spawn_cell(*k, 200 + i as i32 * 150, 300, 48, 220, 4000, 1);
    }
    sim
}

#[test]
fn two_instances_byte_identical_300_ticks() {
    let seed = 0x5EED_2026u64;
    let mut a = build(seed, 1024, 1024);
    let mut b = build(seed, 1024, 1024);
    for t in 0..300u64 {
        if t == 10 {
            let _ = a.hazards.spawn(HazardKind::Wildfire, 300, 300, 30, 800, t);
            let _ = b.hazards.spawn(HazardKind::Wildfire, 300, 300, 30, 800, t);
        }
        if t == 60 {
            for (k, x, y, r) in [
                (HazardKind::Flood, 500, 500, 30),
                (HazardKind::Volcano, 700, 400, 28),
                (HazardKind::Tornado, 400, 700, 24),
                (HazardKind::Earthquake, 600, 600, 40),
            ] {
                let _ = a.hazards.spawn(k, x, y, r, 800, t);
                let _ = b.hazards.spawn(k, x, y, r, 800, t);
            }
        }
        a.step();
        b.step();
        assert_eq!(a.state_hash(), b.state_hash(), "hash diverged at tick {t}");
        assert!(a.state_bytes_equal(&b), "bytes diverged at tick {t}");
    }
    assert!(a.hazards.ended > 0, "hazards should have finished within 300 ticks");
    assert_eq!(a.elems.bounds_violations_total, 0);
    assert_eq!(b.elems.bounds_violations_total, 0);
    assert!(a.weather.cells.len() <= 24);
    assert!(a.hazards.list.len() <= 32);
}

#[test]
fn elem_backlog_caps_work_and_is_deterministic() {
    let seed = 0x5EED_4004u64;
    let mut a = Sim::new(seed, 1024, 1024);
    let mut b = Sim::new(seed, 1024, 1024);
    bench::populate_dense(&mut a.elems, seed, 16_000);
    bench::populate_dense(&mut b.elems, seed, 16_000);
    a.elems.cell_cap = 4_000;
    b.elems.cell_cap = 4_000;
    let mut saw_backlog = false;
    for t in 0..20u64 {
        a.step();
        b.step();
        let es = a.last_elems;
        assert!(es.active_cells > 4_000, "test needs > cap active cells");
        assert!(es.processed_cells <= 4_000 + 1024, "cap + one block tolerance");
        if es.backlog_cells > 0 {
            saw_backlog = true;
        }
        assert_eq!(a.state_hash(), b.state_hash(), "backlog path diverged at tick {t}");
    }
    assert!(saw_backlog, "elem_backlog should be reported");
}

#[test]
fn coarse_field_cap_and_backlog() {
    let mut sim = Sim::new(1, 1024, 1024);
    bench::populate_scattered(&mut sim.elems, 1, 4000);
    // 分散 4000 元素会激活几乎所有块 → 粗格需求接近全图 65,536 > 默认 cap 16,000
    sim.step();
    let es = sim.last_elems;
    assert!(es.coarse_active <= 16_000, "coarse active {} exceeds cap", es.coarse_active);
    assert!(es.coarse_backlog > 0, "expected coarse backlog with scattered elements");
}

#[test]
fn weather_13_kinds_enum_and_spawn_refusal() {
    use weather_elem_bench::weather::{WeatherKind as WK, WEATHER_KINDS};
    assert_eq!(WEATHER_KINDS, 13);
    let names: Vec<&str> = [
        WK::Clear,
        WK::Cloudy,
        WK::Overcast,
        WK::Fog,
        WK::Rain,
        WK::Snow,
        WK::Blizzard,
        WK::Thunderstorm,
        WK::Gale,
        WK::HeatWave,
        WK::ColdWave,
        WK::Drought,
        WK::Sandstorm,
    ]
    .iter()
    .map(|k| k.name())
    .collect();
    assert_eq!(names.len(), 13);
    let mut sim = Sim::new(1, 512, 512);
    for i in 0..30 {
        let _ = sim.weather.spawn_cell(WK::Rain, 50 + i * 10, 50, 16, 200, 1000, 1);
    }
    assert_eq!(sim.weather.cells.len(), 24);
    assert_eq!(sim.weather.refused, 6);
}

#[test]
fn hazard_fsm_all_kinds_instant_earthquake_reaches_done() {
    use weather_elem_bench::hazard::{HazardKind as HK, HazardPhase, IMPLEMENTED_KINDS};
    assert_eq!(IMPLEMENTED_KINDS.len(), 5);
    for kind in IMPLEMENTED_KINDS {
        let mut sim = Sim::new(3, 256, 256);
        let _ = sim.hazards.spawn(kind, 128, 128, 20, 800, 0);
        let mut phases = Vec::new();
        for _ in 0..400 {
            sim.step();
            if let Some(h) = sim.hazards.list.first() {
                if phases.last() != Some(&h.phase) {
                    phases.push(h.phase);
                }
            } else {
                break;
            }
        }
        assert!(sim.hazards.list.is_empty(), "{} not done", kind.name());
        assert_eq!(sim.hazards.ended, 1);
        assert!(!phases.contains(&HazardPhase::Cancelled));
        if kind == HK::Earthquake {
            assert!(phases.contains(&HazardPhase::Active));
            assert!(phases.contains(&HazardPhase::Recover));
        } else {
            assert!(phases.contains(&HazardPhase::Pending));
            assert!(phases.contains(&HazardPhase::Warning));
            assert!(phases.contains(&HazardPhase::Active));
            assert!(phases.contains(&HazardPhase::Waning));
            assert!(phases.contains(&HazardPhase::Recover));
        }
    }
}
