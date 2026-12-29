#![no_main]
use libfuzzer_sys::{fuzz_target, Corpus};

// JSON request body (single or batch): query, operationName, variables, extensions; then execute.
fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(req) = serde_json::from_slice::<async_graphql::BatchRequest>(data) else {
        return Corpus::Reject;
    };
    let schema = async_graphql_mayhem_fuzz::static_schema();
    let _ = futures::executor::block_on(schema.execute_batch(req));
    Corpus::Keep
});
