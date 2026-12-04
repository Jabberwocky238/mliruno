#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vcix.v.sv`: Binary VCIX operation
///
/// Binary VCIX operation with an integer scalar, or floating pointer scalar or
/// vector second operand.
///
/// Correponds to:
/// |Mnemonic|funct6|vm|rs2|rs1|funct3|rd|Destination| Sources|
/// |--|--|--|--|--|--|--|--|--|--|
/// |sf.vc.v.vv|0010--|0|vs2|vs1|000|vd|vector vd|vector vs1, vector vs|
/// |sf.vc.v.xv|0010--|0|vs2|xs1|100|vd|vector vd|scalar xs1, vector vs2|
/// |sf.vc.v.fv|0010--|0|vs2|fs1|101|vd|vector vd|scalar fs1, vector vs2|
///
/// Generic form only (no assembly format).
#[mlir::op(
    "vcix.v.sv",
    results(res),
    ods("opcode" = C::AnyOf(&[
        C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ])),
    kinds(results = [K::Vector]),
    types("vl" = Tp::Or(&[
        Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    ]))
)]
pub struct BinaryOp<'a> {
    #[slot(vs2_ty)]
    pub vs2: ValueId,
    #[slot(op_ty)]
    pub op: ValueId,
    #[slot(vl_ty)]
    pub vl: Vec<ValueId>,
    pub opcode: Attribute<'a>,
    pub vs2_ty: Type<'a>,
    pub op_ty: Type<'a>,
    pub vl_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
