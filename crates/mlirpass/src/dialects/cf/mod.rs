//! mlirpass's side of MLIR 23.1.5's `cf` dialect: the canonicalization patterns of `cf.assert`,
//! `cf.br`, `cf.cond_br` and `cf.switch` (one file per op, sharing `_canonicalize.rs`); none of its
//! ops folds. Upstream's simplification of uniform block arguments behind any `BranchOpInterface`
//! waits on mlirformat's interface: `cf.br` does it over cf's branches.

use mlirformat::cf;

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod assert;
mod br;
mod cond_br;
mod switch;

use _canonicalize::CfRegistry;

impl<'a, O: CfRegistry<'a>> DialectRewrites<'a, O> for mlirformat::cf::CfDialect<'a> {
    type Folds = ();
    type Canonicalizations = BothPatterns<<cf::Assert<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<cf::Br<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<cf::CondBr<'a> as Canonicalize<'a, O>>::Patterns, <cf::Switch<'a> as Canonicalize<'a, O>>::Patterns>>>;
    type Constants = NoConstants;
}
