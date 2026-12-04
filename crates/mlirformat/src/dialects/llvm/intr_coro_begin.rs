#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.begin", format = "$token `,` $mem attr-dict `:` functional-type($token $mem, $res)", results(res))]
pub struct CoroBeginOp<'a> {
    #[slot(token_ty)]
    pub token: ValueId,
    #[slot(mem_ty)]
    pub mem: ValueId,
    #[dtype(is = token)]
    pub token_ty: Type<'a>,
    pub mem_ty: Type<'a>,
    pub res: Type<'a>,
}
