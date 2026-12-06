use super::*;

#[mlir::op(
    "llvm.return",
    format = "attr-dict ($arg^ `:` type($arg))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike)
)]
pub struct ReturnOp {
    #[slot(arg_ty)]
    pub arg: Vec<ValueId>,
    pub arg_ty: Vec<Type<'static>>,
}
