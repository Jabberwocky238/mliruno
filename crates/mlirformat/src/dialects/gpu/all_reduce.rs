#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from gpu.gen.rs ----

/// `gpu.all_reduce`: Reduce values among workgroup.
///
/// The `all_reduce` op reduces the value of every work item across a local
/// workgroup. The result is equal for all work items of a workgroup.
///
/// For example, both
///
/// ```mlir
/// %1 = gpu.all_reduce add %0 {} : (f32) -> (f32)
/// %2 = gpu.all_reduce %0 {
/// ^bb(%lhs : f32, %rhs : f32):
///   %sum = arith.addf %lhs, %rhs : f32
///   "gpu.yield"(%sum) : (f32) -> ()
/// } : (f32) -> (f32)
/// ```
///
/// compute the sum of each work item's %0 value. The first version specifies
/// the accumulation as operation, whereas the second version specifies the
/// accumulation as code region. The reduction operation must be one of:
/// *  Integer types: `add`, `mul`, `minui`, `minsi`, `maxui`, `maxsi`, `and`,
///    `or`, `xor`
/// *  Floating point types: `add`, `mul`, `minnumf`, `maxnumf`, `minimumf`,
///    `maximumf`
///
/// If `uniform` flag is set either none or all work items of a workgroup
/// need to execute this op in convergence.
#[mlir::op("gpu.all_reduce", format = "custom<AllReduceOperation>($op) $value (`uniform` $uniform^)? $body attr-dict `:` functional-type($value, $result)", results(result), traits(IsIsolatedFromAbove, SameOperandsAndResultType), ods("op" = C::DialectCases("gpu.all_reduce_op", Pick::OneOf(&["add", "mul", "minui", "minsi", "minnumf", "maxui", "maxsi", "maxnumf", "and", "or", "xor", "minimumf", "maximumf"])), "uniform" = C::Unit))]
pub struct AllReduceOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Option<Attribute<'a>>,
    pub uniform: bool,
    pub body: RegionId,
    pub result: Type<'a>,
}
