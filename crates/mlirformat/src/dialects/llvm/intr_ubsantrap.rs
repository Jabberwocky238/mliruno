use super::*;

#[mlir::op(
    "llvm.intr.ubsantrap", generic_only,
)]
pub struct UBSanTrap {
    #[attr(name = "failureKind", int = "i8")]
    pub failure_kind: Attribute<'static>,
}
