#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.step operations should be lowered to finer-grained
/// vector primitives.
///
/// `index_bitwidth` is the bitwidth used to materialize `index`-typed steps; a
/// bitwidth of 0 leaves them untouched (e.g. to defer to a later, target-aware
/// lowering). It must not exceed the index storage bitwidth. Integer-typed
/// steps are unaffected by this option.
#[mlir::op("transform.apply_patterns.vector.lower_step", format = "`index_bitwidth` `=` $index_bitwidth attr-dict")]
pub struct ApplyLowerStepPatternsOp<'a> {
    #[attr(int = "i64")]
    pub index_bitwidth: Attribute<'a>,
}
