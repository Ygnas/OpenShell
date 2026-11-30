// SPDX-FileCopyrightText: Copyright (c) 2025-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

//! Compile-time enforcement of crypto backend selection for the supervisor
//! executable.
//!
//! Exactly one of the `crypto-aws-lc` / `crypto-openssl` features must be
//! enabled. A build with neither would panic on first crypto use instead of
//! failing at compile time, and a build with both would compile two backends
//! into one binary with an ambiguous runtime selection.

#[cfg(all(feature = "crypto-aws-lc", feature = "crypto-openssl"))]
compile_error!("openshell-supervisor: enable exactly one of crypto-aws-lc / crypto-openssl");
#[cfg(not(any(feature = "crypto-aws-lc", feature = "crypto-openssl")))]
compile_error!("openshell-supervisor: enable one of crypto-aws-lc / crypto-openssl");
