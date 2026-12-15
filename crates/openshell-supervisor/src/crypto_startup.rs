// SPDX-License-Identifier: Apache-2.0

use miette::{IntoDiagnostic, Result, WrapErr, miette};
use openshell_crypto::CryptoContext;

#[cfg(feature = "crypto-openssl")]
fn selected_context() -> CryptoContext {
    CryptoContext::new(Box::new(openshell_crypto::OpenSsl))
}

#[cfg(all(feature = "crypto-aws-lc", not(feature = "crypto-openssl")))]
fn selected_context() -> CryptoContext {
    CryptoContext::default()
}

/// Install the executable's providers before dependencies can select providers.
pub(super) fn install() -> Result<()> {
    let context = selected_context();
    let tls_provider = context.backend().tls_provider();
    openshell_crypto::install_default_context(context)
        .into_diagnostic()
        .wrap_err("failed to install the supervisor crypto context")?;
    tls_provider
        .install_default()
        .map_err(|_| miette!("failed to install the supervisor TLS provider: already installed"))?;
    if !openshell_crypto::install_jwt_provider() {
        return Err(miette!(
            "failed to install the supervisor JWT provider: already installed"
        ));
    }
    Ok(())
}

/// Tests that bypass `main` still need the explicit OpenSSL context.
#[cfg(test)]
pub(super) fn install_for_test() {
    #[cfg(feature = "crypto-openssl")]
    {
        static INSTALL: std::sync::Once = std::sync::Once::new();
        INSTALL.call_once(|| install().unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_installs_selected_backend() {
        in_fresh_process("startup_installs_selected_backend", || {
            install().unwrap();

            let expected = if cfg!(feature = "crypto-openssl") {
                "openssl"
            } else {
                "aws-lc"
            };
            let backend = openshell_crypto::default_context().backend();
            assert_eq!(backend.capabilities().backend, expected);

            let installed = rustls::crypto::CryptoProvider::get_default().unwrap();
            let expected_tls = backend.tls_provider();
            assert!(
                installed
                    .kx_groups
                    .iter()
                    .map(|group| group.name())
                    .eq(expected_tls.kx_groups.iter().map(|group| group.name()))
            );
        });
    }

    #[test]
    fn startup_rejects_preinstalled_tls_provider() {
        in_fresh_process("startup_rejects_preinstalled_tls_provider", || {
            selected_context()
                .backend()
                .tls_provider()
                .install_default()
                .unwrap();

            let error = install().unwrap_err();
            assert!(error.to_string().contains("TLS provider"));
        });
    }

    #[test]
    fn startup_rejects_preinstalled_jwt_provider() {
        in_fresh_process("startup_rejects_preinstalled_jwt_provider", || {
            assert!(
                selected_context()
                    .backend()
                    .jwt_provider()
                    .install_default()
                    .is_ok()
            );

            let error = install().unwrap_err();
            assert!(error.to_string().contains("JWT provider"));
        });
    }

    // The facade, Rustls, and JWT providers are process-wide singletons.
    fn in_fresh_process(name: &str, check: impl FnOnce()) {
        const CHILD: &str = "OPENSHELL_SUPERVISOR_CRYPTO_TEST_CHILD";
        if std::env::var(CHILD).as_deref() == Ok(name) {
            check();
            return;
        }

        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("crypto_startup::tests::{name}")])
            .env(CHILD, name)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    }
}
