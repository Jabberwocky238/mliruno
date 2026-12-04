#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.read.ptx.sreg.globaltimer.lo", format = "attr-dict `:` type($res)", results(res), kinds(results = [K::Integer]))]
pub struct GlobalTimerLoOp<'a> {
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
