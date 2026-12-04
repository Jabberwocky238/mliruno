#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.ubsantrap", format = "prop-dict attr-dict", ods("failureKind" = C::Int { width: 8, sign: Sign::Signless, min: None, cases: None }))]
pub struct UBSanTrap<'a> {
    #[attr(name = "failureKind", int = "i8")]
    pub failure_kind: Attribute<'a>,
}
