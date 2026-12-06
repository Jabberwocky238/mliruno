use super::*;

#[mlir::op(
    "llvm.intr.ubsantrap",
    format = "prop-dict attr-dict"
)]
pub struct UBSanTrap {
    #[attr(name = "failureKind", int = "i8")]
    pub failure_kind: Attribute<'static>,
}
