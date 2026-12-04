#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.extractvalue`: Extract a value from an LLVM struct.
#[mlir::op("llvm.extractvalue", format = "$container `` $position attr-dict `:` type($container)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("position" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct ExtractValueOp<'a> {
    #[slot(container_ty)]
    pub container: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'a>,
    pub container_ty: Type<'a>,
    #[dtype(field = container_ty)]
    pub res: Type<'a>,
}
