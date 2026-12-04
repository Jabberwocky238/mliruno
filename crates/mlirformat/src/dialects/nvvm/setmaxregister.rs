#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.setmaxregister", format = "$action $regCount attr-dict", ods("regCount" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "action" = C::DialectCases("nvvm.action", Pick::OneOf(&["decrease", "increase"]))))]
pub struct SetMaxRegisterOp<'a> {
    #[attr(name = "regCount", int = "i32")]
    pub reg_count: Attribute<'a>,
    #[attr(dialect = "nvvm<action")]
    pub action: Attribute<'a>,
}
