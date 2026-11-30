// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Startup selection of the crypto backend for the supervisor executable.
//!
//! Each integration test file runs in its own process, so installing the
//! process-wide backend here cannot poison other suites.

use openshell_supervisor::crypto_startup::install_crypto_backend;

#[test]
fn install_succeeds_and_backend_answers_facade_operations() {
    install_crypto_backend().expect("the selected backend must install at startup");

    // FIPS 180-4 SHA-256("abc") through the installed backend.
    let digest = openshell_crypto::sha256(b"abc").expect("facade operation must work");
    assert_eq!(
        digest[..4],
        [0xba, 0x78, 0x16, 0xbf],
        "the installed backend must produce the SHA-256 known answer"
    );
}

#[test]
fn install_is_idempotent_for_the_same_context() {
    install_crypto_backend().expect("first install succeeds");
    // A second call (e.g. a re-entered startup path) reinstalls the same
    // context instance and must succeed, not conflict with itself.
    install_crypto_backend().expect("reinstalling the same backend is idempotent");
}
