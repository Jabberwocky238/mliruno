#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.threadlocal.address", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ThreadlocalAddressOp<'a> {
    #[slot(global_ty)]
    pub global: ValueId,
    pub global_ty: Type<'a>,
    pub res: Type<'a>,
}
