use super::*;

#[test]
fn the_contract_crate_is_on_the_same_abi_version() {
    assert_eq!(ABI_VERSION, bones_engine_wit::ABI_VERSION);
}
