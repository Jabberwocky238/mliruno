#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.update.dpp", format = "attr-dict $old `,` $src `with` $dppCtrl `,` $rowMask `,` $bankMask `,` $boundCtrl `:` type($src)", results(res), ods("dppCtrl" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "rowMask" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "bankMask" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "boundCtrl" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct DPPUpdateOp<'a> {
    #[slot(res)]
    pub old: ValueId,
    #[slot(res)]
    pub src: ValueId,
    #[attr(name = "dppCtrl", int = "i32")]
    pub dpp_ctrl: Attribute<'a>,
    #[attr(name = "rowMask", int = "i32")]
    pub row_mask: Attribute<'a>,
    #[attr(name = "bankMask", int = "i32")]
    pub bank_mask: Attribute<'a>,
    #[attr(name = "boundCtrl", int = "i1")]
    pub bound_ctrl: Attribute<'a>,
    pub res: Type<'a>,
}
