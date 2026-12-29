#![no_main]
use libfuzzer_sys::fuzz_target;

// The SDL / type-system document parser (separate from the executable-document parser).
fuzz_target!(|data: &str| {
    let _ = async_graphql_parser::parse_schema(data);
});
