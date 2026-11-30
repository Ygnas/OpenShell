// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Fail-closed behavior when a conflicting crypto provider is already
//! installed: the supervisor must report a controlled error, never silently
//! continue with the foreign provider.
//!
//! This file deliberately runs in its own process: the foreign context it
//! installs poisons the process for facade use.

use openshell_supervisor::crypto_startup::install_crypto_backend;

#[test]
fn conflicting_provider_fails_closed() {
    // Install a distinct context instance first. The facade treats any
    // non-Arc-identical context as a conflict, even when it wraps the same
    // backend type, which is the same code path a foreign backend takes.
    #[cfg(feature = "crypto-openssl")]
    let foreign = openshell_crypto::CryptoContext::new(Box::new(openshell_crypto::OpenSsl));
    #[cfg(feature = "crypto-aws-lc")]
    let foreign = openshell_crypto::CryptoContext::default();

    openshell_crypto::install_default_context(foreign)
        .expect("installing the foreign context is the test precondition");

    let error = install_crypto_backend()
        .expect_err("a conflicting provider must fail the startup path, not continue");
    let message = error.to_string();
    assert!(
        message.contains("crypto backend"),
        "the error must name the backend installation: {message}"
    );
}
