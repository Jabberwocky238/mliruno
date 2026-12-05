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

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::sparse_tensor::SparseTensorDialect {});
