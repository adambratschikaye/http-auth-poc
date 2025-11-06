use criterion::{Criterion, criterion_group, criterion_main};
use ic_http_auth_wasm::{setup, validate_http_signature};
use wasmtime::{Config, Engine, Instance, Module, OptLevel, Store};

const BASELISE_WASM: &[u8] =
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../baseline.wasm"));

const WIDE_ARITH_WASM: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../wide_arith.wasm"
));

fn benchmark_native(c: &mut Criterion) {
    setup();
    c.bench_function("native", |b| {
        b.iter(|| {
            validate_http_signature();
        });
    });
}

fn benchmark_baseline_wasm(c: &mut Criterion) {
    let mut config = Config::default();
    config.cranelift_opt_level(OptLevel::None);
    let engine = Engine::new(&config).unwrap();
    let module = Module::from_binary(&engine, BASELISE_WASM).unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let setup_func = instance
        .get_typed_func::<(), ()>(&mut store, "setup")
        .unwrap();
    let validate_http_signature_func = instance
        .get_typed_func::<(), ()>(&mut store, "validate_http_signature")
        .unwrap();

    setup_func.call(&mut store, ()).unwrap();

    c.bench_function("baseline_wasm", |b| {
        b.iter(|| {
            validate_http_signature_func.call(&mut store, ()).unwrap();
        });
    });
}

fn benchmark_wide_arith_wasm(c: &mut Criterion) {
    let mut config = Config::default();
    config.cranelift_opt_level(OptLevel::None);
    config.wasm_wide_arithmetic(true);
    let engine = Engine::new(&config).unwrap();
    let module = Module::from_binary(&engine, WIDE_ARITH_WASM).unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let setup_func = instance
        .get_typed_func::<(), ()>(&mut store, "setup")
        .unwrap();
    let validate_http_signature_func = instance
        .get_typed_func::<(), ()>(&mut store, "validate_http_signature")
        .unwrap();

    setup_func.call(&mut store, ()).unwrap();

    c.bench_function("wide_arith_wasm", |b| {
        b.iter(|| {
            validate_http_signature_func.call(&mut store, ()).unwrap();
        });
    });
}

criterion_group!(
    benches,
    benchmark_native,
    benchmark_baseline_wasm,
    benchmark_wide_arith_wasm
);
criterion_main!(benches);
