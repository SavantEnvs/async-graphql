#![no_main]
use libfuzzer_sys::fuzz_target;
use futures::StreamExt;

// Websocket sub-protocols (graphql-ws and graphql-transport-ws): each input line is one client
// message; the output is drained a bounded number of items.
fuzz_target!(|data: &[u8]| {
    let schema = async_graphql_mayhem_fuzz::static_schema().clone();
    let (proto, rest) = match data.split_first() {
        Some((b, rest)) if b & 1 == 0 => (async_graphql::http::WebSocketProtocols::GraphQLWS, rest),
        Some((_, rest)) => (async_graphql::http::WebSocketProtocols::SubscriptionsTransportWS, rest),
        None => return,
    };
    let msgs: Vec<Vec<u8>> = rest.split(|b| *b == b'\n').map(|l| l.to_vec()).collect();
    let ws = async_graphql::http::WebSocket::new(schema, futures::stream::iter(msgs), proto);
    futures::executor::block_on(async move {
        let mut ws = Box::pin(ws);
        let mut n = 0;
        while ws.next().await.is_some() {
            n += 1;
            if n >= 64 {
                break;
            }
        }
    });
});
