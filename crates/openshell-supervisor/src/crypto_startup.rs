// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Process-wide crypto backend installation for the supervisor executable.
//!
//! The supervisor must install its selected backend before any
//! crypto-dependent startup path runs: the debug-rpc branch, shared mode,
//! exporters, gateway connections, JWT handling, or any facade operation.
//! Dependencies such as jsonwebtoken and rustls pick process-wide providers
//! lazily on first use; installing ours first prevents them from choosing
//! their own. A provider already installed by something else is a conflict
//! reported as an error, never a silent fallback to a second backend.

use std::sync::{Once, OnceLock};

use miette::Result;

static INSTALL: Once = Once::new();
static INSTALL_ERROR: OnceLock<String> = OnceLock::new();

/// Install the selected crypto backend and its process-wide protocol
/// providers (jsonwebtoken, rustls).
///
/// The whole sequence runs once per process; repeated calls (a re-entered
/// startup path, or concurrent callers) observe the first attempt's outcome.
/// A conflicting provider fails every call, not just the first.
pub fn install_crypto_backend() -> Result<()> {
    INSTALL.call_once(|| {
        if let Err(err) = install_once() {
            let _ = INSTALL_ERROR.set(err.to_string());
        }
    });
    if let Some(message) = INSTALL_ERROR.get() {
        return Err(miette::miette!("{message}"));
    }
    Ok(())
}

fn install_once() -> Result<()> {
    // Retain one context per process so repeated installs are Arc-identical;
    // a fresh instance would conflict with itself.
    static CONTEXT: OnceLock<openshell_crypto::CryptoContext> = OnceLock::new();

    #[cfg(feature = "crypto-openssl")]
    let context = CONTEXT
        .get_or_init(|| openshell_crypto::CryptoContext::new(Box::new(openshell_crypto::OpenSsl)))
        .clone();
    #[cfg(feature = "crypto-aws-lc")]
    let context = CONTEXT
        .get_or_init(openshell_crypto::CryptoContext::default)
        .clone();

    openshell_crypto::install_default_context(context).map_err(|err| {
        miette::miette!(
            "failed to install the selected crypto backend (a conflicting provider may already be installed): {err}"
        )
    })?;

    // jsonwebtoken's process-wide provider must be ours before dependencies
    // (for example SPIFFE's JWT handling) can lazily install their own. A
    // false return cannot distinguish a foreign provider from our own racing
    // sibling, so only the single serialized first attempt decides.
    if !openshell_crypto::install_jwt_provider() {
        return Err(miette::miette!(
            "failed to install the selected JWT provider; a conflicting provider may already be installed"
        ));
    }

    // rustls's process default backs the reqwest/tonic/tokio-rustls
    // consumers. At startup nothing legitimate has installed one yet; an
    // existing provider here is foreign and must not be silently kept.
    if rustls::crypto::CryptoProvider::get_default().is_some() {
        return Err(miette::miette!(
            "a rustls crypto provider is already installed; refusing to continue with a foreign provider"
        ));
    }
    openshell_crypto::tls::ensure_default_provider();

    Ok(())
}
