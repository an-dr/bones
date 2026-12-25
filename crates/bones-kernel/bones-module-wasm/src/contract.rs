//! Host-side bindings for the `bones:extension` WIT package, from the
//! contract crate, so `host` never names where they are generated.

pub use bones_engine_wit::host::*;

#[cfg(test)]
mod tests {
    use super::*;
    use bones::extension::host_api::{Host, Level};

    #[test]
    fn generated_bindings_expose_the_extension_world_and_level_enum() {
        let _ = Level::Debug;
        let _ = Level::Info;
        let _ = Level::Warn;
        let _ = Level::Error;
        fn _assert_world_type_exists(_: &Extension) {}
        fn _assert_host_import_trait_exists<T: Host>() {}
    }
}
