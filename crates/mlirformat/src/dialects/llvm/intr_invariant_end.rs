#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.invariant.end", format = "$start `,` $size `,` $ptr attr-dict `:` qualified(type($ptr))", ods("size" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct InvariantEndOp<'a> {
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'a>,
    #[dtype(is = "!llvm.ptr")]
    pub start_ty: Type<'a>,
    pub ptr_ty: Type<'a>,
}
