#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.mma`: Warp synchronous matrix-multiply accumulate using tensor cores.
#[mlir::op("nvvm.wmma.mma", format = "$args attr-dict `:` functional-type($args, $res)", results(res), ods("m" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "n" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "k" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "layoutA" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "layoutB" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "eltypeA" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "eltypeB" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"]))))]
pub struct WMMAMmaOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "layoutA", dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'a>,
    #[attr(name = "layoutB", dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'a>,
    #[attr(name = "eltypeA", dialect = "nvvm.mma_type")]
    pub eltype_a: Attribute<'a>,
    #[attr(name = "eltypeB", dialect = "nvvm.mma_type")]
    pub eltype_b: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
