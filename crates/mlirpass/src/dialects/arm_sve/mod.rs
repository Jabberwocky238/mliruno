//! mlirpass's side of MLIR 23.1.5's `arm_sve` dialect: which of its ops fold, the canonicalization
//! patterns of its ops, how it makes constants. None is ported yet (the old code waits in
//! `src/legacy/`).

use mlircontext::Registry;

use crate::rewrite::{DialectRewrites, NoConstants};

impl<'a, O: Registry> DialectRewrites<'a, O> for mlirformat::arm_sve::ArmSveDialect<'a> {
    type Folds = ();
    type Canonicalizations = ();
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::arm_sve::ArmSveDialect {});
