use super::{Request, Result as AiResult};
use crate::{DecodeError, DecodeMessage, EncodeMessage};

#[test]
fn messages_round_trip() {
    let request = Request {
        request_id: 7,
        request: r#"{"action":"describe"}"#,
    };
    assert_eq!(Request::decode(&request.encode()).unwrap(), request);
    let result = AiResult {
        requester: "editor",
        request_id: 7,
        result: r#"{"findings":[]}"#,
    };
    assert_eq!(AiResult::decode(&result.encode()).unwrap(), result);
}

#[test]
fn a_document_may_be_longer_than_a_framed_string() {
    let long = "x".repeat(usize::from(u16::MAX) + 1);
    let result = AiResult {
        requester: "editor",
        request_id: 1,
        result: &long,
    };
    assert_eq!(AiResult::decode(&result.encode()).unwrap(), result);
}

#[test]
fn a_document_that_is_not_text_is_refused() {
    let decoded = Request::decode(&[1, 0, 0, 0, 0xff]);
    assert_eq!(decoded, Err(DecodeError::InvalidUtf8));
}
