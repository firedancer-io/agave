#![cfg(feature = "agave-unstable-api")]

//! Cross-domain conformance harnesses for Agave.

#[cfg(feature = "ffi")]
use {
    solana_accounts_db::{
        accounts::Accounts,
        accounts_db::{ACCOUNTS_DB_CONFIG_FOR_TESTING, AccountsDb, AccountsDbConfig},
    },
    std::{num::NonZeroUsize, sync::Arc},
};

#[cfg(feature = "ffi")]
pub mod block;
#[cfg(feature = "ffi")]
pub mod cost;
#[cfg(feature = "ffi")]
pub mod features;
#[cfg(feature = "ffi")]
pub mod gossip;
#[cfg(feature = "ffi")]
pub mod shred;
#[cfg(feature = "ffi")]
pub mod txn;

#[cfg(feature = "ffi")]
pub use agave_conformance_ffi::{sol_compat_fini, sol_compat_init};
#[cfg(feature = "ffi")]
pub use solana_svm_conformance::{
    elf_loader::sol_compat_elf_loader_v1, instr::sol_compat_instr_execute_v1,
    serialization::sol_compat_vm_serialize_execute_v1, syscall::sol_compat_vm_syscall_execute_v1,
    txn::sol_compat_svm_txn_execute_v1,
};

#[cfg(feature = "ffi")]
fn new_accounts_for_conformance() -> Accounts {
    let config = AccountsDbConfig {
        num_background_threads: NonZeroUsize::new(1),
        read_cache_limit_bytes: Some((0, 0)),
        read_cache_num_shards: Some(2),
        skip_initial_hash_calc: true,
        ..ACCOUNTS_DB_CONFIG_FOR_TESTING
    };
    let accounts_db = AccountsDb::new_for_tests_with_config(Vec::new(), config);
    Accounts::new(Arc::new(accounts_db))
}
