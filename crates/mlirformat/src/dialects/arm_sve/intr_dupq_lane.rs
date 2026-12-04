#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sve.intr.dupq_lane", results(res), ods("lane" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector]))]
pub struct DupQLaneIntrOp<'a> {
    #[slot(v_ty)]
    pub v: ValueId,
    #[attr(int = "i64")]
    pub lane: Attribute<'a>,
    pub v_ty: Type<'a>,
    pub res: Type<'a>,
}
