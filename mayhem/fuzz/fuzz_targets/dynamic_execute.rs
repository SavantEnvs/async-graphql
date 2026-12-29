#![no_main]
use libfuzzer_sys::fuzz_target;

// The dynamic-schema path: its own resolver, type-check and validation code.
fuzz_target!(|data: &str| {
    let schema = async_graphql_mayhem_fuzz::dynamic_schema();
    let _ = futures::executor::block_on(schema.execute(data));
});
