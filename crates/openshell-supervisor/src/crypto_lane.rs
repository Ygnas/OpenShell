// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Compile-time enforcement of crypto backend selection for the supervisor
//! package (lib and bin).
//!
//! Exactly one of the `crypto-aws-lc` / `crypto-openssl` features must be
//! enabled. A build with neither would panic on first crypto use instead of
//! failing at compile time, and a build with both would compile two backends
//! into one binary with an ambiguous runtime selection.
//!
//! These guards fire after dependency compilation, so on a "neither" build
//! the pinned forks (ml-kem, ssh-key) can fail first with their own
//! unresolved-import errors, and on a "both" build ml-kem reports duplicate
//! definitions before the supervisor is reached; the pinned aws-sigv4 fork
//! emits its own clear guard in both cases. These guards are the deliberate,
//! readable failure for the supervisor package itself and hold even if the
//! forks' incidental failure modes are later fixed.

#[cfg(all(feature = "crypto-aws-lc", feature = "crypto-openssl"))]
compile_error!("openshell-supervisor: enable exactly one of crypto-aws-lc / crypto-openssl");
#[cfg(not(any(feature = "crypto-aws-lc", feature = "crypto-openssl")))]
compile_error!("openshell-supervisor: enable one of crypto-aws-lc / crypto-openssl");
