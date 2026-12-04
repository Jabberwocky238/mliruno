#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from vcix.gen.rs ----

/// `vcix.v.iv`: Binary VCIX operation with an immediate second operand
///
/// Binary VCIX operation with an immediate second operand.
///
/// Correponds to:
/// |Mnemonic|funct6|vm|rs2|rs1|funct3|rd|Destination|Sources|
/// |--|--|--|--|--|--|--|--|--|
/// |sf.vc.v.iv|0010--|0|vs2|simm|011|vd|vector vd| simm[4:0]  vector vs2|
///
/// Generic form only (no assembly format).
#[mlir::op(
    "vcix.v.iv",
    results(res),
    ods(
        "opcode" = C::AnyOf(&[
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
        ]),
        "imm" = C::AnyOf(&[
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
        ])
    ),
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
pub struct BinaryImmOp<'a> {
    #[slot(vs2_ty)]
    pub vs2: ValueId,
    #[slot(vl_ty)]
    pub vl: Vec<ValueId>,
    pub opcode: Attribute<'a>,
    pub imm: Attribute<'a>,
    pub vs2_ty: Type<'a>,
    pub vl_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
