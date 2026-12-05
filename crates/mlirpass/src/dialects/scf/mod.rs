//! mlirpass's side of MLIR 23.1.5's `scf` dialect: the fold of `scf.if` and the canonicalization
//! patterns of its ops (one file per op, sharing `_canonicalize.rs`); its constants are arith's.
//! Not yet: the RegionBranchOpInterface patterns (dead / duplicate region inputs, inlining a
//! region branch op), which need the interface in mlirformat.

use mlirformat::scf;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod _slots;
mod execute_region;
mod r#for;
mod forall;
mod r#if;
mod parallel;
mod r#while;

use _canonicalize::ScfRegistry;
use forall::DimOfForallOp;

impl<'a, O: ScfRegistry<'a>> DialectRewrites<'a, O> for mlirformat::scf::ScfDialect<'a> {
    type Folds = (scf::If<'a>, ());
    type Canonicalizations = BothPatterns<<scf::ExecuteRegion<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::For<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::ForallOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::If<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::ParallelOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<scf::While<'a> as Canonicalize<'a, O>>::Patterns, (DimOfForallOp, ())>>>>>>;
    type Constants = ArithConstants;
}

// The dialect's ops of mlirpass's interfaces
mlirpass::interfaces!(mlirformat::scf::ScfDialect {
    PromotableRegionOpInterface(ExecuteRegion, For, If, IndexSwitch, While, ForallOp, ParallelOp, ReduceOp)
});
