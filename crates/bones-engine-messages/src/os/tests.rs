use super::*;
use crate::{DecodeError, DecodeMessage, EncodeMessage, Message};

/// Every action with its topic and tag. These are the wire format: changing
/// one silently repoints every guest already built against it.
#[test]
fn each_action_keeps_its_topic_and_tag() {
    fn check<'a, M>(message: M, bytes: &'a [u8], topic: &str, tag: u8)
    where
        M: EncodeMessage + DecodeMessage<'a> + PartialEq + core::fmt::Debug,
    {
        assert_eq!(M::TOPIC, topic);
        assert_eq!(message.encode(), bytes);
        assert_eq!(bytes[4], tag);
        assert_eq!(M::decode(bytes).unwrap(), message);
    }
    macro_rules! cases {
        ($($request:ident $action:ident::$variant:ident $topic:literal $tag:literal,)+) => {
            $(check(
                $request { request_id: 1, action: $action::$variant, value: "hi" },
                &[1, 0, 0, 0, $tag, 2, 0, b'h', b'i'],
                $topic,
                $tag,
            );)+
        };
    }
    cases! {
        ClipboardRequest ClipboardAction::Read "os/clipboard" 0,
        ClipboardRequest ClipboardAction::Write "os/clipboard" 1,
        OpenRequest OpenAction::Url "os/open" 2,
        DialogRequest DialogAction::PickFile "os/dialog" 3,
        DialogRequest DialogAction::PickFolder "os/dialog" 4,
        OpenRequest OpenAction::Directory "os/open" 5,
        FetchRequest FetchAction::Url "os/fetch" 6,
    }
}

#[test]
fn a_topic_refuses_the_action_of_another() {
    let fetch = FetchRequest {
        request_id: 1,
        action: FetchAction::Url,
        value: "https://example.com",
    }
    .encode();
    assert_eq!(
        ClipboardRequest::decode(&fetch),
        Err(DecodeError::InvalidTag {
            message: "os/clipboard action",
            tag: 6
        })
    );
}

#[test]
fn a_request_refuses_trailing_bytes() {
    let mut bytes = DialogRequest {
        request_id: 1,
        action: DialogAction::PickFile,
        value: "",
    }
    .encode();
    bytes.push(0);
    assert_eq!(
        DialogRequest::decode(&bytes),
        Err(DecodeError::TrailingBytes)
    );
}

#[test]
fn result_round_trips_both_outcomes() {
    for result in [
        Result {
            request_id: 3,
            accepted: true,
            value: "C:/chosen.txt",
            error: "",
        },
        Result {
            request_id: 4,
            accepted: false,
            value: "",
            error: "unsafe URL",
        },
    ] {
        assert_eq!(Result::decode(&result.encode()).unwrap(), result);
    }
}

#[test]
fn a_refused_result_is_not_an_error() {
    // A cancelled dialog: nothing was chosen, and nothing went wrong. The
    // two are distinguishable only because `accepted` exists.
    let cancelled = Result {
        request_id: 5,
        accepted: false,
        value: "",
        error: "",
    };
    let bytes = cancelled.encode();
    let decoded = Result::decode(&bytes).unwrap();
    assert!(!decoded.accepted);
    assert!(decoded.error.is_empty());
}

#[test]
fn result_refuses_a_non_boolean_accepted() {
    assert_eq!(
        Result::decode(&[1, 0, 0, 0, 2, 0, 0, 0, 0]),
        Err(DecodeError::InvalidTag {
            message: "os result accepted",
            tag: 2
        })
    );
}

#[test]
fn topics_are_the_documented_names() {
    assert_eq!(Result::TOPIC, "os/result");
}

#[test]
fn caller_aware_replies_round_trip_and_reject_malformed_payloads() {
    for (accepted, value, error) in [(true, "copied", ""), (false, "", ""), (false, "", "busy")] {
        let reply = Reply {
            requester: "editor",
            request_id: 7,
            accepted,
            value,
            error,
        };
        let bytes = reply.encode();
        assert_eq!(Reply::decode(&bytes).unwrap(), reply);
        for len in 0..bytes.len() {
            assert!(Reply::decode(&bytes[..len]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert_eq!(Reply::decode(&trailing), Err(DecodeError::TrailingBytes));
        let mut invalid_bool = bytes;
        invalid_bool[2 + "editor".len() + 4] = 2;
        assert!(matches!(
            Reply::decode(&invalid_bool),
            Err(DecodeError::InvalidTag { .. })
        ));
    }
    assert_eq!(Reply::TOPIC, "os/reply");
}
