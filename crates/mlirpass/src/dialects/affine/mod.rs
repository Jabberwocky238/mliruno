//! mlirpass's side of MLIR 23.1.5's `affine` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`); its constants are arith's

use mlirformat::affine;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod apply;
mod delinearize_index;
mod r#for;
mod r#if;
mod linearize_index;
mod load;
mod max;
mod min;
mod parallel;
mod prefetch;
mod store;
mod vector_load;
mod vector_store;

use _canonicalize::AffineRegistry;

impl<'a, O: AffineRegistry<'a>> DialectRewrites<'a, O> for mlirformat::affine::AffineDialect<'a> {
    type Folds = (affine::Apply<'a>, (affine::AffineDelinearizeIndexOp<'a>, (affine::Min<'a>, (affine::Max<'a>, (affine::For<'a>, (affine::If<'a>, (affine::AffineLinearizeIndexOp<'a>, (affine::Load<'a>, (affine::Parallel<'a>, ())))))))));
    type Canonicalizations = BothPatterns<<affine::Apply<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::AffineDelinearizeIndexOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::If<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::AffineLinearizeIndexOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::Load<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::Max<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::Min<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::AffinePrefetchOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::Store<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::AffineVectorLoadOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<affine::AffineVectorStoreOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>>>>;
    type Constants = ArithConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::affine::AffineDialect {});
