#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.f16.fp8`: Scaled convert fp8 from packed vector to f16, updating tied result
///
/// Convert a fp8 byte from `src`, selected by
/// `srcSelIndex`, to f16 while multiplying it by the expontent of `scale`,
/// and place it into the `dstLoHiSel`th bit
/// of `oldVdst` preserving the other element of that vector in
/// the return value.
///
/// The bytes are stored as an `i32` and not a `<4 x i8>`.
#[mlir::op(
    "rocdl.cvt.scalef32.f16.fp8",
    format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "srcSelIndex" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "dstLoHiSel" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(
        operands = [
            K::Vector,
            K::Integer,
            K::Float
        ],
        results = [K::Vector]
    ),
    types(
        "oldVdst" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "src" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ])
    )
)]
pub struct CvtScaleF32F16Fp8Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "srcSelIndex", int = "i32")]
    pub src_sel_index: Attribute<'a>,
    #[attr(name = "dstLoHiSel", int = "i1")]
    pub dst_lo_hi_sel: Attribute<'a>,
    #[dtype(is = "vector<2xf16>")]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xf16>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_f16_fp8_upstream {
            input: r#"llvm.func @rocdl_8bit_floats(%source: i32, %source_half: f16, %source_bfloat: bf16, %source_packed: vector<2xf16>, %stoch: i32) -> i32 {
  %c4 = llvm.mlir.constant(1.0 : f32) : f32
  %false = llvm.mlir.constant(false) : i1
  %v1 = rocdl.cvt.f32.bf8 %source[0] : f32
  %v1_scaled = rocdl.cvt.scalef32.f32.bf8 %source[0], %c4 : f32
  %v2 = rocdl.cvt.f32.fp8 %source[0] : f32
  %v2_scaled = rocdl.cvt.scalef32.f32.fp8 %source[0], %c4 : f32
  %v3_scaled = rocdl.cvt.scalef32.pk.f16.bf8 %source[false], %c4 : vector<2xf16>
  %v4_scaled = rocdl.cvt.scalef32.pk.f16.fp8 %source[false], %c4 : vector<2xf16>
  %v5 = rocdl.cvt.scalef32.f16.fp8 %source[0], %c4 -> %source_packed[false] : vector<2xf16>
  %v6 = rocdl.cvt.scalef32.f16.bf8 %source[0], %c4 -> %source_packed[false] : vector<2xf16>
  %v7 = rocdl.cvt.scalef32.pk.bf16.bf8 %source[false], %c4 : vector<2xbf16>
  %v8 = rocdl.cvt.scalef32.pk.bf16.fp8 %source[false], %c4 : vector<2xbf16>
  %source2 = rocdl.cvt.pk.bf8.f32 %v1, %v2 -> %source[false] : i32
  %source3 = rocdl.cvt.pk.fp8.f32 %v1, %v2 -> %source2[false] : i32
  %source4 = rocdl.cvt.sr.bf8.f32 %v1, %stoch -> %source3[2] : i32
  %source5 = rocdl.cvt.sr.fp8.f32 %v2, %stoch -> %source4[3] : i32
  %source5_scaled = rocdl.cvt.scalef32.sr.fp8.f32 %v2, %stoch, %c4 -> %source4[3] : i32
  %source5_scaled_half = rocdl.cvt.scalef32.sr.fp8.f16 %source_half, %stoch, %c4 -> %source4[3] : i32
  %source5_scaled_bfloat = rocdl.cvt.scalef32.sr.fp8.bf16 %source_bfloat, %stoch, %c4 -> %source4[3] : i32
  %source6 = rocdl.cvt.sr.bf8.f32 %v1, %stoch -> %source3[3] : i32
  %source6_scaled  = rocdl.cvt.scalef32.sr.bf8.f32 %v2, %stoch, %c4 -> %source3[3] : i32
  %source6_scaled_half = rocdl.cvt.scalef32.sr.bf8.f16 %source_half, %stoch, %c4 -> %source3[3] : i32
  %source6_scaled_bfloat = rocdl.cvt.scalef32.sr.bf8.bf16 %source_bfloat, %stoch, %c4 -> %source3[3] : i32
  %source7_scaled = rocdl.cvt.scalef32.pk.f32.fp8 %source[false], %c4 : vector<2xf32>
  %source8_scaled = rocdl.cvt.scalef32.pk.f32.bf8 %source[false], %c4 : vector<2xf32>
  llvm.return %source5 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_8bit_floats(%arg0: i32, %arg1: f16, %arg2: bf16, %arg3: vector<2xf16>, %arg4: i32) -> i32 {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.constant(false) : i1
    %2 = rocdl.cvt.f32.bf8 %arg0[0] : f32
    %3 = rocdl.cvt.scalef32.f32.bf8 %arg0[0], %0 : f32
    %4 = rocdl.cvt.f32.fp8 %arg0[0] : f32
    %5 = rocdl.cvt.scalef32.f32.fp8 %arg0[0], %0 : f32
    %6 = rocdl.cvt.scalef32.pk.f16.bf8 %arg0[false], %0 : vector<2xf16>
    %7 = rocdl.cvt.scalef32.pk.f16.fp8 %arg0[false], %0 : vector<2xf16>
    %8 = rocdl.cvt.scalef32.f16.fp8 %arg0[0], %0 -> %arg3[false] : vector<2xf16>
    %9 = rocdl.cvt.scalef32.f16.bf8 %arg0[0], %0 -> %arg3[false] : vector<2xf16>
    %10 = rocdl.cvt.scalef32.pk.bf16.bf8 %arg0[false], %0 : vector<2xbf16>
    %11 = rocdl.cvt.scalef32.pk.bf16.fp8 %arg0[false], %0 : vector<2xbf16>
    %12 = rocdl.cvt.pk.bf8.f32 %2, %4 -> %arg0[false] : i32
    %13 = rocdl.cvt.pk.fp8.f32 %2, %4 -> %12[false] : i32
    %14 = rocdl.cvt.sr.bf8.f32 %2, %arg4 -> %13[2] : i32
    %15 = rocdl.cvt.sr.fp8.f32 %4, %arg4 -> %14[3] : i32
    %16 = rocdl.cvt.scalef32.sr.fp8.f32 %4, %arg4, %0 -> %14[3] : i32
    %17 = rocdl.cvt.scalef32.sr.fp8.f16 %arg1, %arg4, %0 -> %14[3] : i32
    %18 = rocdl.cvt.scalef32.sr.fp8.bf16 %arg2, %arg4, %0 -> %14[3] : i32
    %19 = rocdl.cvt.sr.bf8.f32 %2, %arg4 -> %13[3] : i32
    %20 = rocdl.cvt.scalef32.sr.bf8.f32 %4, %arg4, %0 -> %13[3] : i32
    %21 = rocdl.cvt.scalef32.sr.bf8.f16 %arg1, %arg4, %0 -> %13[3] : i32
    %22 = rocdl.cvt.scalef32.sr.bf8.bf16 %arg2, %arg4, %0 -> %13[3] : i32
    %23 = rocdl.cvt.scalef32.pk.f32.fp8 %arg0[false], %0 : vector<2xf32>
    %24 = rocdl.cvt.scalef32.pk.f32.bf8 %arg0[false], %0 : vector<2xf32>
    llvm.return %15 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, f16, bf16, vector<2xf16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_8bit_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f16, %arg2: bf16, %arg3: vector<2xf16>, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "llvm.mlir.constant"() <{value = false}> : () -> i1
    %2 = "rocdl.cvt.f32.bf8"(%arg0) <{byteSel = 0 : i32}> : (i32) -> f32
    %3 = "rocdl.cvt.scalef32.f32.bf8"(%arg0, %0) <{srcSelIndex = 0 : i32}> : (i32, f32) -> f32
    %4 = "rocdl.cvt.f32.fp8"(%arg0) <{byteSel = 0 : i32}> : (i32) -> f32
    %5 = "rocdl.cvt.scalef32.f32.fp8"(%arg0, %0) <{srcSelIndex = 0 : i32}> : (i32, f32) -> f32
    %6 = "rocdl.cvt.scalef32.pk.f16.bf8"(%arg0, %0) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf16>
    %7 = "rocdl.cvt.scalef32.pk.f16.fp8"(%arg0, %0) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf16>
    %8 = "rocdl.cvt.scalef32.f16.fp8"(%arg3, %arg0, %0) <{dstLoHiSel = false, srcSelIndex = 0 : i32}> : (vector<2xf16>, i32, f32) -> vector<2xf16>
    %9 = "rocdl.cvt.scalef32.f16.bf8"(%arg3, %arg0, %0) <{dstLoHiSel = false, srcSelIndex = 0 : i32}> : (vector<2xf16>, i32, f32) -> vector<2xf16>
    %10 = "rocdl.cvt.scalef32.pk.bf16.bf8"(%arg0, %0) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xbf16>
    %11 = "rocdl.cvt.scalef32.pk.bf16.fp8"(%arg0, %0) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xbf16>
    %12 = "rocdl.cvt.pk.bf8.f32"(%2, %4, %arg0) <{wordSel = false}> : (f32, f32, i32) -> i32
    %13 = "rocdl.cvt.pk.fp8.f32"(%2, %4, %12) <{wordSel = false}> : (f32, f32, i32) -> i32
    %14 = "rocdl.cvt.sr.bf8.f32"(%2, %arg4, %13) <{byteSel = 2 : i32}> : (f32, i32, i32) -> i32
    %15 = "rocdl.cvt.sr.fp8.f32"(%4, %arg4, %14) <{byteSel = 3 : i32}> : (f32, i32, i32) -> i32
    %16 = "rocdl.cvt.scalef32.sr.fp8.f32"(%14, %4, %arg4, %0) <{dstSelIndex = 3 : i32}> : (i32, f32, i32, f32) -> i32
    %17 = "rocdl.cvt.scalef32.sr.fp8.f16"(%14, %arg1, %arg4, %0) <{dstSelIndex = 3 : i32}> : (i32, f16, i32, f32) -> i32
    %18 = "rocdl.cvt.scalef32.sr.fp8.bf16"(%14, %arg2, %arg4, %0) <{dstSelIndex = 3 : i32}> : (i32, bf16, i32, f32) -> i32
    %19 = "rocdl.cvt.sr.bf8.f32"(%2, %arg4, %13) <{byteSel = 3 : i32}> : (f32, i32, i32) -> i32
    %20 = "rocdl.cvt.scalef32.sr.bf8.f32"(%13, %4, %arg4, %0) <{dstSelIndex = 3 : i32}> : (i32, f32, i32, f32) -> i32
    %21 = "rocdl.cvt.scalef32.sr.bf8.f16"(%13, %arg1, %arg4, %0) <{dstSelIndex = 3 : i32}> : (i32, f16, i32, f32) -> i32
    %22 = "rocdl.cvt.scalef32.sr.bf8.bf16"(%13, %arg2, %arg4, %0) <{dstSelIndex = 3 : i32}> : (i32, bf16, i32, f32) -> i32
    %23 = "rocdl.cvt.scalef32.pk.f32.fp8"(%arg0, %0) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf32>
    %24 = "rocdl.cvt.scalef32.pk.f32.bf8"(%arg0, %0) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf32>
    "llvm.return"(%15) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
