#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.yield`: Yield a value from a region
///
/// This operation is used to yield a single value from a within a region. It
/// is used to create dynamically sized tensors
/// (see `tensor.generate` and `tensor.pad` ops).
#[mlir::op("tensor.yield", format = "$value attr-dict `:` type($value)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [GenerateOp, PadOp], IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}
