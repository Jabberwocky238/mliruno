#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.read.ptx.sreg.clock64", format = "attr-dict `:` type($res)", results(res), kinds(results = [K::Integer]))]
pub struct Clock64Op<'a> {
    #[dtype(is = i64)]
    pub res: Type<'a>,
}
