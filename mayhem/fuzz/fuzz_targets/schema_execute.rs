#![no_main]
use libfuzzer_sys::fuzz_target;

// Whole pipeline on a query string: parse, validation rules, depth/complexity limits, variable
// coercion, resolvers and introspection.
fuzz_target!(|data: &str| {
    let schema = async_graphql_mayhem_fuzz::static_schema();
    let _ = futures::executor::block_on(schema.execute(data));
});
