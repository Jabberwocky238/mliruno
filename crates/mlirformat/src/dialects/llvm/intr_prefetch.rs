#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.prefetch", ods("rw" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "hint" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "cache" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct Prefetch<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i32")]
    pub rw: Attribute<'a>,
    #[attr(int = "i32")]
    pub hint: Attribute<'a>,
    #[attr(int = "i32")]
    pub cache: Attribute<'a>,
    pub addr_ty: Type<'a>,
}
