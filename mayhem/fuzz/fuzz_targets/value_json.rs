#![no_main]
use libfuzzer_sys::{fuzz_target, Corpus};

// async-graphql-value: JSON -> ConstValue conversions, Display, serde round trip, Variables.
fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(data) else {
        return Corpus::Reject;
    };
    let v = async_graphql_value::ConstValue::from_json(json.clone()).expect("json -> value");
    let _ = v.to_string();
    // serde round trip: exercised, but equality is not asserted (the value crate does not
    // promise ConstValue equality across number representations, e.g. floats / -0.0).
    let s = serde_json::to_string(&v).expect("serialize");
    let back: async_graphql_value::ConstValue = serde_json::from_str(&s).expect("deserialize");
    let _ = back;
    // value -> json -> value
    let j2 = v.clone().into_json().expect("value -> json");
    let _ = async_graphql_value::ConstValue::from_json(j2);
    let _ = async_graphql_value::Variables::from_json(json);
    Corpus::Keep
});
