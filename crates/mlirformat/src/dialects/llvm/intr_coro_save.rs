#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.save", format = "$handle attr-dict `:` functional-type($handle, $res)", results(res), traits(TokenProducerTrait))]
pub struct CoroSaveOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'a>,
    pub res: Type<'a>,
}
