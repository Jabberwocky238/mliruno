#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// If `memberCnt` is 0, the member count is retained from a previous initialization.
///
/// Example:
/// ```mlir
/// // Signal a named barrier with variable ID.
/// rocdl.s.barrier.signal.var %ptr member_cnt = 1 : !llvm.ptr<3>
/// ```
#[mlir::op("rocdl.s.barrier.signal.var", format = "$ptr `member_cnt` `=` $memberCnt attr-dict `:` qualified(type($ptr))", ods("memberCnt" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct BarrierSignalVarOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(name = "memberCnt", int = "i32")]
    pub member_cnt: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}
