#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Initialize a named barrier with member count.
/// rocdl.s.barrier.init %ptr member_cnt = 1 : !llvm.ptr<3>
/// ```
#[mlir::op("rocdl.s.barrier.init", format = "$ptr `member_cnt` `=` $memberCnt attr-dict `:` qualified(type($ptr))", ods("memberCnt" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct BarrierInitOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(name = "memberCnt", int = "i32")]
    pub member_cnt: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}
