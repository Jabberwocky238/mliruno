#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.insertvalue`: Insert a value into an LLVM struct.
#[mlir::op("llvm.insertvalue", format = "$value `,` $container `` $position attr-dict `:` type($container)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("position" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct InsertValueOp<'a> {
    #[slot(res)]
    pub container: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'a>,
    #[dtype(field = res)]
    pub value_ty: Type<'a>,
    pub res: Type<'a>,
}
