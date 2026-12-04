#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.fake.use", format = "$args attr-dict `:` type($args)")]
pub struct FakeUseOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'a>>,
}
