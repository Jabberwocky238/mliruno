#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.invariant.start", format = "$size `,` $ptr attr-dict `:` qualified(type($ptr))", results(res), ods("size" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct InvariantStartOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'a>,
    pub ptr_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr")]
    pub res: Type<'a>,
}
