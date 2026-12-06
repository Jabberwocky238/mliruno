use super::*;

#[mlir::op(
    "llvm.intr.fake.use",
    format = "$args attr-dict `:` type($args)"
)]
pub struct FakeUseOp {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'static>>,
}
