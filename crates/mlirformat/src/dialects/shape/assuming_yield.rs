#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.assuming_yield`: Yield operation
///
/// This yield operation represents a return operation within the
/// `shape.assuming` operation region. The operation takes variable number of
/// operands and produces no results. The operand number and types must match
/// the number and types of parent `shape.assuming` results.
#[mlir::op("shape.assuming_yield", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::shape::AssumingOp], IsTerminator, ReturnLike), effects())]
pub struct AssumingYieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
