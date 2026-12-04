#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.size", format = "attr-dict `:` type($res)", results(res))]
pub struct CoroSizeOp<'a> {
    pub res: Type<'a>,
}
