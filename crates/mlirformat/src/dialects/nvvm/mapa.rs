#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.mapa", format = "$a`,` $b attr-dict `:` type($a) `->` type($res)", results(res), traits(NVVMRequiresSM = [900]), kinds(operands = [K::Any, K::Integer]))]
pub struct MapaOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub b_ty: Type<'a>,
    pub res: Type<'a>,
}
