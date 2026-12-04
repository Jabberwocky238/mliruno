#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.alloca", results(res), effects(alloc(result = 0, resource = "AutomaticAllocationScopeResource")), ods("alignment" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "elem_type" = C::Type(None), "inalloca" = C::Unit), kinds(operands = [K::Integer]))]
pub struct AllocaOp<'a> {
    #[slot(array_size_ty, name = "arraySize")]
    pub array_size: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub elem_type: Attribute<'a>,
    pub inalloca: bool,
    pub array_size_ty: Type<'a>,
    pub res: Type<'a>,
}
