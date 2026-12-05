//! mlirpass's side of MLIR 23.1.5's `sparse_tensor` dialect: which of its ops fold, the canonicalization
//! patterns of its ops, how it makes constants. Ported: `sparse_tensor.iterate`'s pattern.

use mlircontext::{Contains, Registry};
use mlirformat::sparse_tensor::IterateOp;

use crate::rewrite::{Canonicalize, DialectRewrites, NoConstants};

mod iterate;

impl<'a, O: Registry + Contains<IterateOp<'a>>> DialectRewrites<'a, O> for mlirformat::sparse_tensor::SparseTensorDialect<'a> {
    type Folds = ();
    type Canonicalizations = <IterateOp<'a> as Canonicalize<'a, O>>::Patterns;
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::sparse_tensor::SparseTensorDialect {});
