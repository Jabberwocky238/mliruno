use super::*;

#[mlir::op(
    "llvm.addrspacecast",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct AddrSpaceCastOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
