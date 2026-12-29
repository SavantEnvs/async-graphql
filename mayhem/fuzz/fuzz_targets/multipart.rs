#![no_main]
use libfuzzer_sys::{fuzz_target, Corpus};

// GraphQL multipart request spec: `operations` + `map` JSON parts and file parts. The boundary is
// the fixed one the seeds use; the content-type header is an input the caller controls, kept fixed.
fuzz_target!(|data: &[u8]| -> Corpus {
    let body = futures::io::Cursor::new(data.to_vec());
    let r = futures::executor::block_on(async_graphql::http::receive_batch_body(
        Some("multipart/form-data; boundary=X"),
        body,
        async_graphql::http::MultipartOptions::default(),
    ));
    match r {
        Ok(_) => Corpus::Keep,
        Err(_) => Corpus::Reject,
    }
});
