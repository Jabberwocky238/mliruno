//! mlirpass's side of MLIR 23.1.5's `scf` dialect: the fold of `scf.if` and the canonicalization
//! patterns of its ops (one file per op, sharing `_canonicalize.rs`); its constants are arith's.
//! The region branch ops (`scf.execute_region`, `scf.for`, `scf.if`, `scf.index_switch`,
//! `scf.while`) also have the region branch patterns (`crate::region_branch`, their side in
//! `_region_branch.rs`).

use mlirformat::scf;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod _region_branch;
mod _slots;
mod execute_region;
mod r#for;
mod forall;
mod r#if;
mod parallel;
mod r#while;
mod index_switch;

use _canonicalize::ScfRegistry;
use forall::DimOfForallOp;

impl<'a, O: ScfRegistry<'a>> DialectRewrites<'a, O> for mlirformat::scf::ScfDialect<'a> {
    type Folds = (scf::If<'a>, ());
    type Canonicalizations = BothPatterns<<scf::ExecuteRegion<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::For<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::ForallOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::If<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::ParallelOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::While<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::IndexSwitch<'a> as Canonicalize<'a, O>>::Patterns, (DimOfForallOp, ())>>>>>>>;
    type Constants = ArithConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces
mlirpass::interfaces!(mlirformat::scf::ScfDialect {
    PromotableRegionOpInterface(ExecuteRegion, For, If, IndexSwitch, While, ForallOp, ParallelOp, ReduceOp)
});
