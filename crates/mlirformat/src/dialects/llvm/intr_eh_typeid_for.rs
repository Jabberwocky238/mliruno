#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.eh.typeid.for", format = "$type_info attr-dict `:` functional-type($type_info, $res)", results(res))]
pub struct EhTypeidForOp<'a> {
    #[slot(type_info_ty)]
    pub type_info: ValueId,
    pub type_info_ty: Type<'a>,
    pub res: Type<'a>,
}
