#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.load`: Warp synchronous matrix load
#[mlir::op("nvvm.wmma.load", format = "$ptr `,` $stride attr-dict `:` functional-type($ptr, $res)", results(res), ods("m" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "n" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "k" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "layout" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "eltype" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "frag" = C::DialectCases("nvvm.mma_frag", Pick::OneOf(&["a", "b", "c"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct WMMALoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_frag")]
    pub frag: Attribute<'a>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub stride_ty: Type<'a>,
    pub res: Type<'a>,
}
