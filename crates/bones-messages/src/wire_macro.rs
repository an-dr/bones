//! `wire_message!`: a message that is a list of fields, written once.
//!
//! Field kinds: `u8`, `u32`, `i32`, `f32`, `bool` (one byte), `str` (length-
//! prefixed), and `rest` (the payload's remaining bytes as UTF-8, last
//! field only). A message without a `rest` field rejects trailing bytes.

macro_rules! wire_ty {
    ($lt:lifetime; str) => { &$lt str };
    ($lt:lifetime; rest) => { &$lt str };
    ($lt:lifetime; $kind:ident) => { wire_ty!($kind) };
    (u8) => { u8 };
    (u32) => { u32 };
    (i32) => { i32 };
    (f32) => { f32 };
    (bool) => { bool };
}

macro_rules! wire_put {
    ($w:expr, u8, $v:expr) => {
        $w.u8($v)
    };
    ($w:expr, u32, $v:expr) => {
        $w.u32($v)
    };
    ($w:expr, i32, $v:expr) => {
        $w.i32($v)
    };
    ($w:expr, f32, $v:expr) => {
        $w.f32($v)
    };
    ($w:expr, bool, $v:expr) => {
        $w.u8($v as u8)
    };
    ($w:expr, str, $v:expr) => {
        $w.str($v)
    };
    ($w:expr, rest, $v:expr) => {
        $w.bytes($v.as_bytes())
    };
}

macro_rules! wire_get {
    ($r:expr, u8) => {
        $r.read_u8()?
    };
    ($r:expr, u32) => {
        $r.read_u32()?
    };
    ($r:expr, i32) => {
        $r.read_i32()?
    };
    ($r:expr, f32) => {
        $r.read_f32()?
    };
    ($r:expr, bool) => {
        $r.read_u8()? != 0
    };
    ($r:expr, str) => {
        $r.read_str()?
    };
    ($r:expr, rest) => {
        $r.read_str_rest()?
    };
}

macro_rules! wire_message {
    (
        $(#[$meta:meta])*
        $name:ident<$lt:lifetime>, $topic:literal,
        { $( $(#[$fmeta:meta])* $field:ident : $kind:ident ),* $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name<$lt> {
            $( $(#[$fmeta])* pub $field: wire_ty!($lt; $kind), )*
        }

        impl<$lt> $crate::Message for $name<$lt> {
            const TOPIC: &'static str = $topic;
        }

        impl<$lt> $crate::EncodeMessage for $name<$lt> {
            fn encode(&self) -> Vec<u8> {
                let writer = $crate::Writer::new();
                $( let writer = wire_put!(writer, $kind, self.$field); )*
                writer.finish()
            }
        }

        impl<$lt> $crate::DecodeMessage<$lt> for $name<$lt> {
            fn decode(payload: &$lt [u8]) -> Result<Self, $crate::DecodeError> {
                let mut reader = $crate::Reader::new(payload);
                let message = Self { $( $field: wire_get!(reader, $kind), )* };
                reader.finish()?;
                Ok(message)
            }
        }
    };
    (
        $(#[$meta:meta])*
        $name:ident, $topic:literal,
        { $( $(#[$fmeta:meta])* $field:ident : $kind:ident ),* $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            $( $(#[$fmeta])* pub $field: wire_ty!($kind), )*
        }

        impl $crate::Message for $name {
            const TOPIC: &'static str = $topic;
        }

        impl $crate::EncodeMessage for $name {
            fn encode(&self) -> Vec<u8> {
                let writer = $crate::Writer::new();
                $( let writer = wire_put!(writer, $kind, self.$field); )*
                writer.finish()
            }
        }

        impl<'a> $crate::DecodeMessage<'a> for $name {
            fn decode(payload: &'a [u8]) -> Result<Self, $crate::DecodeError> {
                let mut reader = $crate::Reader::new(payload);
                let message = Self { $( $field: wire_get!(reader, $kind), )* };
                reader.finish()?;
                Ok(message)
            }
        }
    };
}
