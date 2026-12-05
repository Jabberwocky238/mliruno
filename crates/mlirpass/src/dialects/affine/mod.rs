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

    // upstream `AffineInlinerInterface`

    /// Into an affine loop or conditional only a region of one block whose ops have no effect
    /// (upstream also takes the affine loads and stores that stay valid there:
    /// `remainsLegalAfterInline`, not done yet)
    fn is_legal_to_inline_region(ssa: &mlircontext::SSA<'a, O>, dest: mlircontext::RegionId, src: mlircontext::RegionId, _: bool) -> bool {
        if !ssa.region_parent(dest).is_some_and(|d| affine_construct(ssa, d)) {
            return false;
        }
        let [block] = ssa.blocks(src) else { return false };
        ssa.block_ops(*block).all(|o| crate::analysis::has_no_effect(ssa, o))
    }

    /// Into a region of an affine scope, or of an affine loop or conditional
    fn is_legal_to_inline_op(ssa: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, dest: mlircontext::RegionId, _: bool) -> bool {
        ssa.region_parent(dest).is_some_and(|d| ssa.spec(d).traits.set.affine_scope || affine_construct(ssa, d))
    }
}

/// Whether `op` is an `affine.for`, `affine.parallel` or `affine.if`
fn affine_construct<'a, O: AffineRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
    ssa.is::<affine::For<'a>>(op) || ssa.is::<affine::Parallel<'a>>(op) || ssa.is::<affine::If<'a>>(op)
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::affine::AffineDialect {});
