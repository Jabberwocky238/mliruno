use super::*;

#[mlir::op(
    "llvm.intr.ubsantrap",
    generic_only,
)]
pub struct UBSanTrap {
    #[name = "failureKind"]
    #[attr(int = "i8")]
    pub failure_kind: Attribute<'static>,
}
