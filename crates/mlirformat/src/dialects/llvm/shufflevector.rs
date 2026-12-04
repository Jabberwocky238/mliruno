#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.shufflevector`: Construct a permutation of two vectors.
///
/// Generic form only (directive `custom<ShuffleType>`).
#[mlir::op("llvm.shufflevector", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("mask" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct ShuffleVectorOp<'a> {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v1_ty)]
    pub v2: ValueId,
    #[attr(dense = "i32")]
    pub mask: Attribute<'a>,
    pub v1_ty: Type<'a>,
    pub res: Type<'a>,
}
