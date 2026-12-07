use criterion::criterion_main;

use aoc_benchmarking::aoc_benches;
use dusty_shed::DustyShed;
use foggy_forest::FoggyForest;
use fulminating_farmland::FulminatingFarmland;
use perilous_pier::PerilousPier;
use rhythmic_factory::RhythmicFactory;
// import_marker

criterion_main! {
    benches
}

aoc_benches! {
    5,
    (
        day_001,
        "../day-001-dusty-shed/input.txt",
        DustyShed,
        "Combined (including parsing)"
    ),
    (
        day_002,
        "../day-002-fulminating-farmland/input.txt",
        FulminatingFarmland,
        "Combined (including parsing)"
    ),
    (
        day_003,
        "../day-003-foggy-forest/input.txt",
        FoggyForest,
        "Combined (including parsing)"
    ),
    (
        day_004,
        "../day-004-perilous-pier/input.txt",
        PerilousPier,
        "Combined (including parsing)"
    ),
    (
        day_005,
        "../day-005-rhythmic-factory/input.txt",
        RhythmicFactory,
        "Combined (including parsing)"
    ),
    // bench_marker
}
