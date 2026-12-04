#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.free", format = "$id `,` $handle attr-dict `:` functional-type($id $handle, $res)", results(res))]
pub struct CoroFreeOp<'a> {
    #[slot(id_ty)]
    pub id: ValueId,
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = token)]
    pub id_ty: Type<'a>,
    pub handle_ty: Type<'a>,
    pub res: Type<'a>,
}
