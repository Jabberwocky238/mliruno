use super::*;

#[mlir::op(
    "llvm.intr.fake.use",
    format = "$args attr-dict `:` type($args)",
    traits(LLVM_Type(args))
)]
pub struct FakeUseOp {
    pub args: Vec<ValueId>,
}
