#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.rcp.approx.ftz.f", format = "$arg attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Float], results = [K::Float]))]
pub struct RcpApproxFtzF32Op<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[dtype(is = f32)]
    pub arg_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}
