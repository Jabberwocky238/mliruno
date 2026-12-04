#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.result`: Extract a result from an operation
///
/// `pdl.result` operations extract result edges from an operation node within
/// a pattern or rewrite region. The provided index is zero-based, and
/// represents the concrete result to extract, i.e. this is not the result index
/// as defined by the ODS definition of the operation.
///
/// Example:
///
/// ```mlir
/// // Extract a result:
/// %operation = pdl.operation ...
/// %pdl_result = pdl.result 1 of %operation
///
/// // Imagine the following IR being matched:
/// %result_0, %result_1 = foo.op ...
///
/// // If the example pattern snippet above were matching against `foo.op` in
/// // the IR snippet, `%pdl_result` would correspond to `%result_1`.
/// ```
#[mlir::op("pdl.result", format = "$index `of` $parent attr-dict", results(val), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("index" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct ResultOp<'a> {
    #[slot(parent_ty)]
    pub parent: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub parent_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub val: Type<'a>,
}
