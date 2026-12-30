use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// One request to the `os` module.
///
/// - Each ability has a topic of its own, so an application can grant the
///   clipboard without the network.
/// - All of them have one payload: an id, an action, and a value. The action's
///   tag is unique across the topics; add new ones at the end, and never
///   renumber one.
macro_rules! os_request {
    ($request:ident, $topic:literal, $description:literal, $action:ident {
        $($(#[$doc:meta])* $variant:ident = $tag:literal,)+
    }) => {
        #[doc = $description]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $request<'a> {
            /// Echoed on [`super::Reply`]; unique among your own open requests.
            pub request_id: u32,
            /// What to do with `value`.
            pub action: $action,
            /// The action's one argument; empty for an action that takes none.
            pub value: &'a str,
        }

        #[doc = concat!("What a [`", stringify!($request), "`] asks for.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum $action {
            $($(#[$doc])* $variant,)+
        }

        impl Message for $request<'_> {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $request<'_> {
            fn encode(&self) -> Vec<u8> {
                let tag = match self.action {
                    $($action::$variant => $tag,)+
                };
                Writer::new()
                    .u32(self.request_id)
                    .u8(tag)
                    .str(self.value)
                    .finish()
            }
        }

        impl<'a> DecodeMessage<'a> for $request<'a> {
            fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
                let mut reader = Reader::new(payload);
                let request_id = reader.read_u32()?;
                let action = match reader.read_u8()? {
                    $($tag => $action::$variant,)+
                    tag => {
                        return Err(DecodeError::InvalidTag {
                            message: concat!($topic, " action"),
                            tag,
                        })
                    }
                };
                let value = reader.read_str()?;
                reader.finish()?;
                Ok(Self {
                    request_id,
                    action,
                    value,
                })
            }
        }
    };
}

os_request!(ClipboardRequest, "os/clipboard", "Reads or replaces the text on the system clipboard.", ClipboardAction {
    /// Answers the clipboard's text. `value` is ignored.
    Read = 0,
    /// Replaces the clipboard's text with `value`.
    Write = 1,
});

os_request!(OpenRequest, "os/open", "Opens something outside the application.", OpenAction {
    /// Opens `value` in the user's browser. The host refuses a scheme it does
    /// not trust.
    Url = 2,
    /// Reveals the directory `value` in the desktop's file manager.
    Directory = 5,
});

os_request!(DialogRequest, "os/dialog", "Asks the user in a dialog of the system.", DialogAction {
    /// Asks for one existing file, with `value` as the dialog title.
    PickFile = 3,
    /// Asks for one folder, with `value` as the dialog title.
    PickFolder = 4,
    /// Asks where to save, with `value` as the suggested file name. Answers
    /// the path and writes nothing.
    SaveFile = 7,
});

os_request!(FetchRequest, "os/fetch", "Fetches something from the network.", FetchAction {
    /// Fetches `value` over HTTPS and answers `"{content-type};base64,{data}"`,
    /// which becomes a data URI with `data:` in front. For a small payload,
    /// such as an avatar or a manifest: the host caps the size and the wait.
    Url = 6,
});
