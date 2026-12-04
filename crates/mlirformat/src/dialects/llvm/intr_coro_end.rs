#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.end", format = "$handle `,` $unwind `,` $retvals attr-dict `:` functional-type($handle $unwind $retvals, $res)", results(res), kinds(operands = [K::Any, K::Integer, K::Any]))]
pub struct CoroEndOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[slot(unwind_ty)]
    pub unwind: ValueId,
    #[slot(retvals_ty)]
    pub retvals: ValueId,
    pub handle_ty: Type<'a>,
    #[dtype(is = i1)]
    pub unwind_ty: Type<'a>,
    #[dtype(is = token)]
    pub retvals_ty: Type<'a>,
    pub res: Type<'a>,
}
