//! mlirpass's side of MLIR 23.1.5's `cf` dialect: the canonicalization patterns of `cf.assert`,
//! `cf.br`, `cf.cond_br` and `cf.switch` (one file per op, sharing `_canonicalize.rs`); none of its
//! ops folds. The uniform block arguments `cf.br` simplifies are read off every predecessor
//! through mlirformat's `BranchOpInterface`.

use mlirformat::cf;

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod assert;
mod br;
mod cond_br;
mod switch;
#[cfg(all(feature = "dialect.scf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.ub"))]
mod lift_to_scf;

use _canonicalize::CfRegistry;
#[cfg(all(feature = "dialect.scf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.ub"))]
pub use lift_to_scf::LiftCfToScf;

impl<'a, O: CfRegistry<'a>> DialectRewrites<'a, O> for mlirformat::cf::CfDialect<'a> {
    type Folds = ();
    type Canonicalizations = BothPatterns<<cf::Assert<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<cf::Br<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<cf::CondBr<'a> as Canonicalize<'a, O>>::Patterns, <cf::Switch<'a> as Canonicalize<'a, O>>::Patterns>>>;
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
mlirpass::interfaces!(mlirformat::cf::CfDialect {});
