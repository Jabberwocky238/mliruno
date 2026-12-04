#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.return", format = "attr-dict ($arg^ `:` type($arg))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct ReturnOp<'a> {
    #[slot(arg_ty)]
    pub arg: Vec<ValueId>,
    pub arg_ty: Vec<Type<'a>>,
}
