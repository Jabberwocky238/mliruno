//! MLIR's `test` dialect (mlir/test/lib/Dialect/Test) for mlirpass's tests (SPEC P4-4): its
//! declaration is mlirformat's (`crates/mlirformat/tests/test_dialect/`, read in place, not copied),
//! mlirpass's side of it is here, and a test composes it with the upstream dialects in its registry.

#[path = "../../../mlirformat/tests/test_dialect/plugin.rs"]
mod plugin;
#[path = "../../../mlirformat/tests/test_dialect/rules.rs"]
mod rules;
#[path = "../../../mlirformat/tests/test_dialect/test.rs"]
mod test;
#[path = "../../../mlirformat/tests/test_dialect/test_ops.rs"]
mod test_ops;
mod slots;

pub use test::TestDialect;

use mlirpass::{DialectRewrites, NoConstants};

/// mlirpass's side of `test`: none of its ops fold or has canonicalization patterns here (its
/// memory slot interfaces are in `slots.rs`)
impl<'a, O> DialectRewrites<'a, O> for TestDialect<'a> {
    type Folds = ();
    type Canonicalizations = ();
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces
mlirpass::interfaces!(test::TestDialect {
    PromotableAllocationOpInterface(TestMultiSlotAlloca),
    DestructurableAllocationOpInterface(TestMultiSlotAlloca),
    PromotableOpInterface(TestTransparentAlias, TestTransparentCastAlias, TestTransparentDualAlias, TestPartialAlias, TestSlotTracker),
    PromotableAliaserInterface(TestTransparentAlias, TestTransparentCastAlias, TestTransparentDualAlias, TestPartialAlias)
});
