//! #788 — admin roles must not be granted to the DAO contract itself: the
//! contract cannot sign, so an admin, pauser or admin-transfer target equal to
//! the contract address would leave the role permanently unusable.

use super::common::*;
use crate::Error;

#[test]
fn add_admin_rejects_the_contract_address() {
    let s = setup(3);
    let contract = s.client.address.clone();
    let res = s.client.try_add_admin(&s.admin, &contract);
    assert_eq!(res, Err(Ok(Error::InvalidRecipient)));
}

#[test]
fn set_pauser_rejects_the_contract_address() {
    let s = setup(3);
    let contract = s.client.address.clone();
    let res = s.client.try_set_pauser(&s.admin, &contract);
    assert_eq!(res, Err(Ok(Error::InvalidRecipient)));
}

#[test]
fn propose_admin_transfer_rejects_the_contract_address() {
    let s = setup(3);
    let contract = s.client.address.clone();
    let res = s.client.try_propose_admin_transfer(&s.admin, &contract);
    assert_eq!(res, Err(Ok(Error::InvalidRecipient)));
}
