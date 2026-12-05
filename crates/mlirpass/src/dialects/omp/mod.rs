//! mlirpass's side of MLIR 23.1.5's `omp` dialect: the canonicalization pattern of
//! `omp.atomic.update`; none of its ops folds

use mlirformat::omp;

use crate::rewrite::{Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod atomic_update;

use _canonicalize::OmpRegistry;

impl<'a, O: OmpRegistry<'a>> DialectRewrites<'a, O> for mlirformat::omp::OmpDialect<'a> {
    type Folds = ();
    type Canonicalizations = <omp::AtomicUpdateOp<'a> as Canonicalize<'a, O>>::Patterns;
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::omp::OmpDialect {});
