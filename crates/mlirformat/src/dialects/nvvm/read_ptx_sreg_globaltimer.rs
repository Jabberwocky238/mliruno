#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.read.ptx.sreg.globaltimer", format = "attr-dict `:` type($res)", results(res), kinds(results = [K::Integer]))]
pub struct GlobalTimerOp<'a> {
    #[dtype(is = i64)]
    pub res: Type<'a>,
}
