//! mlirpass's side of MLIR 23.1.5's `async` dialect: which of its ops fold, the canonicalization
//! patterns of its ops, how it makes constants. Its own transform: async-to-async-runtime.

#[cfg(all(feature = "dialect.cf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
mod to_async_runtime;
#[cfg(all(feature = "dialect.cf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use to_async_runtime::AsyncToAsyncRuntime;

use mlircontext::Registry;

use crate::rewrite::{DialectRewrites, NoConstants};

impl<'a, O: Registry> DialectRewrites<'a, O> for mlirformat::r#async::AsyncDialect<'a> {
    type Folds = ();
    type Canonicalizations = ();
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::r#async::AsyncDialect {});
