#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.pk.fp4.bf16`: Scale and convert two bf16 to packed fp4 with stochiastic rounding, updating tied vector
///
/// Convert two packed bf16 values to packed
/// fp4, dividing by the exponent part of `scale`
/// before doing so and using `seed` as the random seed for
/// stochiastic rounding.
///
/// The two scaled values are packed (little-endian)
/// into a byte. That byte is used to update the `dstSelIndex`th
/// byte of `oldVdst`, which is returned in its entirity.
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk.fp4.bf16",
    format = "attr-dict $src `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("dstSelIndex" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Integer,
            K::Vector,
            K::Integer,
            K::Float
        ],
        results = [K::Integer]
    ),
    types(
        "oldVdst" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "src" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "seed" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct CvtScaleF32SrPkFp4Bf16Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstSelIndex", int = "i32")]
    pub dst_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = "vector<2xbf16>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_sr_pk_fp4_bf16_upstream {
            input: r#"llvm.func @rocdl_4_bit_floats(
    %v8f4: i32, %f32: f32, %v2f32: vector<2xf32>, %v2f16: vector<2xf16>,
    %v2bf16: vector<2xbf16>, %seed: i32, %scale: f32) {

  %f32_to_fp4 = rocdl.cvt.scalef32.pk.fp4.f32 %f32, %f32, %scale -> %v8f4[0] : i32
  %f16_to_fp4 = rocdl.cvt.scalef32.pk.fp4.f16 %v2f16, %scale -> %v8f4[1] : i32
  %bf16_to_fp4 = rocdl.cvt.scalef32.pk.fp4.bf16 %v2bf16, %scale -> %v8f4[0] : i32

  %fp4_to_f32 = rocdl.cvt.scalef32.pk.f32.fp4 %v8f4[0], %scale : vector<2xf32>
  %fp4_to_f16 = rocdl.cvt.scalef32.pk.f16.fp4 %v8f4[1], %scale : vector<2xf16>
  %fp4_to_bf16 = rocdl.cvt.scalef32.pk.bf16.fp4 %v8f4[0], %scale : vector<2xbf16>

  %f32_to_fp4_sr = rocdl.cvt.scalef32.sr.pk.fp4.f32 %v2f32, %seed, %scale -> %v8f4[0] : i32
  %f16_to_fp4_sr = rocdl.cvt.scalef32.sr.pk.fp4.f16 %v2f16, %seed, %scale -> %v8f4[1] : i32
  %bf16_to_fp4_sr = rocdl.cvt.scalef32.sr.pk.fp4.bf16 %v2bf16, %seed, %scale -> %v8f4[0] : i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl_4_bit_floats(%arg0: i32, %arg1: f32, %arg2: vector<2xf32>, %arg3: vector<2xf16>, %arg4: vector<2xbf16>, %arg5: i32, %arg6: f32) {
    %0 = rocdl.cvt.scalef32.pk.fp4.f32 %arg1, %arg1, %arg6 -> %arg0[0] : i32
    %1 = rocdl.cvt.scalef32.pk.fp4.f16 %arg3, %arg6 -> %arg0[1] : i32
    %2 = rocdl.cvt.scalef32.pk.fp4.bf16 %arg4, %arg6 -> %arg0[0] : i32
    %3 = rocdl.cvt.scalef32.pk.f32.fp4 %arg0[0], %arg6 : vector<2xf32>
    %4 = rocdl.cvt.scalef32.pk.f16.fp4 %arg0[1], %arg6 : vector<2xf16>
    %5 = rocdl.cvt.scalef32.pk.bf16.fp4 %arg0[0], %arg6 : vector<2xbf16>
    %6 = rocdl.cvt.scalef32.sr.pk.fp4.f32 %arg2, %arg5, %arg6 -> %arg0[0] : i32
    %7 = rocdl.cvt.scalef32.sr.pk.fp4.f16 %arg3, %arg5, %arg6 -> %arg0[1] : i32
    %8 = rocdl.cvt.scalef32.sr.pk.fp4.bf16 %arg4, %arg5, %arg6 -> %arg0[0] : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, vector<2xf32>, vector<2xf16>, vector<2xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_4_bit_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: vector<2xf32>, %arg3: vector<2xf16>, %arg4: vector<2xbf16>, %arg5: i32, %arg6: f32):
    %0 = "rocdl.cvt.scalef32.pk.fp4.f32"(%arg0, %arg1, %arg1, %arg6) <{dstSelIndex = 0 : i32}> : (i32, f32, f32, f32) -> i32
    %1 = "rocdl.cvt.scalef32.pk.fp4.f16"(%arg0, %arg3, %arg6) <{dstSelIndex = 1 : i32}> : (i32, vector<2xf16>, f32) -> i32
    %2 = "rocdl.cvt.scalef32.pk.fp4.bf16"(%arg0, %arg4, %arg6) <{dstSelIndex = 0 : i32}> : (i32, vector<2xbf16>, f32) -> i32
    %3 = "rocdl.cvt.scalef32.pk.f32.fp4"(%arg0, %arg6) <{srcSelIndex = 0 : i32}> : (i32, f32) -> vector<2xf32>
    %4 = "rocdl.cvt.scalef32.pk.f16.fp4"(%arg0, %arg6) <{srcSelIndex = 1 : i32}> : (i32, f32) -> vector<2xf16>
    %5 = "rocdl.cvt.scalef32.pk.bf16.fp4"(%arg0, %arg6) <{srcSelIndex = 0 : i32}> : (i32, f32) -> vector<2xbf16>
    %6 = "rocdl.cvt.scalef32.sr.pk.fp4.f32"(%arg0, %arg2, %arg5, %arg6) <{dstSelIndex = 0 : i32}> : (i32, vector<2xf32>, i32, f32) -> i32
    %7 = "rocdl.cvt.scalef32.sr.pk.fp4.f16"(%arg0, %arg3, %arg5, %arg6) <{dstSelIndex = 1 : i32}> : (i32, vector<2xf16>, i32, f32) -> i32
    %8 = "rocdl.cvt.scalef32.sr.pk.fp4.bf16"(%arg0, %arg4, %arg5, %arg6) <{dstSelIndex = 0 : i32}> : (i32, vector<2xbf16>, i32, f32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
