use super::*;

#[test]
fn requests_and_replies_round_trip() {
    for request in [Request::Load, Request::Save(b""), Request::Save(b"level=3")] {
        assert_eq!(Request::decode(&request.encode()), Ok(request));
    }
    for reply in [
        Reply::State(b""),
        Reply::State(b"level=3"),
        Reply::Saved,
        Reply::Failed("disk full"),
    ] {
        assert_eq!(Reply::decode(&reply.encode()), Ok(reply));
    }
}

#[test]
fn an_empty_or_unknown_payload_is_neither_a_request_nor_a_reply() {
    for payload in [&b""[..], b"\x09"] {
        assert!(Request::decode(payload).is_err());
        assert!(Reply::decode(payload).is_err());
    }
}

#[test]
fn a_failure_never_reads_as_an_empty_state() {
    assert_eq!(Reply::State(b"").into_state(), Ok(Vec::new()));
    assert_eq!(Reply::Failed("denied").into_state(), Err("denied".into()));
    assert_eq!(Reply::Failed("denied").into_saved(), Err("denied".into()));
    assert!(Reply::Saved.into_state().is_err());
}

#[test]
fn bytes_after_a_message_without_content_are_an_error() {
    assert!(Request::decode(&[0, 1]).is_err());
    assert!(Reply::decode(&[1, 0]).is_err());
}
