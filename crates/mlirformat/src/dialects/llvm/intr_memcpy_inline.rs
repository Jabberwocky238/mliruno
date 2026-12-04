#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.memcpy.inline", effects(write(operand = 0), read(operand = 1)), ods("isVolatile" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct MemcpyInlineOp<'a> {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    pub len: Attribute<'a>,
    #[attr(name = "isVolatile", int = "i1")]
    pub is_volatile: Attribute<'a>,
    pub access_groups: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub dst_ty: Type<'a>,
    pub src_ty: Type<'a>,
}
