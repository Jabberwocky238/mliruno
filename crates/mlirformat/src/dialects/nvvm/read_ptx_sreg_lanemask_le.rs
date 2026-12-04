#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.read.ptx.sreg.lanemask.le", format = "attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Integer]))]
pub struct LaneMaskLeOp<'a> {
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
