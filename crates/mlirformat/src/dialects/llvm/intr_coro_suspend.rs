#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.suspend", format = "$save `,` $final attr-dict `:` type($res)", results(res), kinds(operands = [K::Any, K::Integer]))]
pub struct CoroSuspendOp<'a> {
    #[slot(save_ty)]
    pub save: ValueId,
    #[slot(final_ty, name = "final")]
    pub final_: ValueId,
    #[dtype(is = token)]
    pub save_ty: Type<'a>,
    #[dtype(is = i1)]
    pub final_ty: Type<'a>,
    pub res: Type<'a>,
}
