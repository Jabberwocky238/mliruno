#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.2xpk16.bf6.f32`: Scale and convert two vector<16xf32> to 32 packed bf6
///
/// Convert 32 single-precision float values, packed into two length-16
/// vectors that will be logically concanenated, to packed bf6, dividing by the exponent part of `scale`
/// before doing so.
#[mlir::op(
    "rocdl.cvt.scalef32.2xpk16.bf6.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Float
        ],
        results = [K::Vector]
    ),
    types(
        "src0" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "src1" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                6
            )
        ])
    )
)]
pub struct CvtScaleF322xPk16Bf6F32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<16xf32>")]
    pub src0_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub src1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<6xi32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_2xpk16_bf6_f32_upstream {
            input: r#"llvm.func @rocdl_6_bit_floats(
    %v32f6: vector<6xi32>, %v16f32: vector<16xf32>, %v32f32: vector<32xf32>,
    %v32f16: vector<32xf16>, %v32bf16: vector<32xbf16>, %seed: i32,
    %scale: f32) {
  %f32_to_bf6 = rocdl.cvt.scalef32.2xpk16.bf6.f32 %v16f32, %v16f32, %scale : vector<6xi32>
  %f32_to_fp6 = rocdl.cvt.scalef32.2xpk16.fp6.f32 %v16f32, %v16f32, %scale : vector<6xi32>
  %f16_to_bf6 = rocdl.cvt.scalef32.pk32.bf6.f16 %v32f16, %scale : vector<6xi32>
  %f16_to_fp6 = rocdl.cvt.scalef32.pk32.fp6.f16 %v32f16, %scale : vector<6xi32>
  %bf16_to_bf6 = rocdl.cvt.scalef32.pk32.bf6.bf16 %v32bf16, %scale : vector<6xi32>
  %bf16_to_fp6 = rocdl.cvt.scalef32.pk32.fp6.bf16 %v32bf16, %scale : vector<6xi32>

  %bf6_to_f32 = rocdl.cvt.scalef32.pk32.f32.bf6 %v32f6, %scale : vector<32xf32>
  %fp6_to_f32 = rocdl.cvt.scalef32.pk32.f32.fp6 %v32f6, %scale : vector<32xf32>
  %bf6_to_f16 = rocdl.cvt.scalef32.pk32.f16.bf6 %v32f6, %scale : vector<32xf16>
  %fp6_to_f16 = rocdl.cvt.scalef32.pk32.f16.fp6 %v32f6, %scale : vector<32xf16>
  %bf6_to_bf16 = rocdl.cvt.scalef32.pk32.bf16.bf6 %v32f6, %scale : vector<32xbf16>
  %fp6_to_bf16 = rocdl.cvt.scalef32.pk32.bf16.fp6 %v32f6, %scale : vector<32xbf16>

  %f32_to_bf6_sr = rocdl.cvt.scalef32.sr.pk32.bf6.f32 %v32f32, %seed, %scale : vector<6xi32>
  %f32_to_fp6_sr = rocdl.cvt.scalef32.sr.pk32.fp6.f32 %v32f32, %seed, %scale : vector<6xi32>
  %f16_to_bf6_sr = rocdl.cvt.scalef32.sr.pk32.bf6.f16 %v32f16, %seed, %scale : vector<6xi32>
  %f16_to_fp6_sr = rocdl.cvt.scalef32.sr.pk32.fp6.f16 %v32f16, %seed, %scale : vector<6xi32>
  %bf16_to_bf6_sr = rocdl.cvt.scalef32.sr.pk32.bf6.bf16 %v32bf16, %seed, %scale : vector<6xi32>
  %bf16_to_fp6_sr = rocdl.cvt.scalef32.sr.pk32.fp6.bf16 %v32bf16, %seed, %scale : vector<6xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl_6_bit_floats(%arg0: vector<6xi32>, %arg1: vector<16xf32>, %arg2: vector<32xf32>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: i32, %arg6: f32) {
    %0 = rocdl.cvt.scalef32.2xpk16.bf6.f32 %arg1, %arg1, %arg6 : vector<6xi32>
    %1 = rocdl.cvt.scalef32.2xpk16.fp6.f32 %arg1, %arg1, %arg6 : vector<6xi32>
    %2 = rocdl.cvt.scalef32.pk32.bf6.f16 %arg3, %arg6 : vector<6xi32>
    %3 = rocdl.cvt.scalef32.pk32.fp6.f16 %arg3, %arg6 : vector<6xi32>
    %4 = rocdl.cvt.scalef32.pk32.bf6.bf16 %arg4, %arg6 : vector<6xi32>
    %5 = rocdl.cvt.scalef32.pk32.fp6.bf16 %arg4, %arg6 : vector<6xi32>
    %6 = rocdl.cvt.scalef32.pk32.f32.bf6 %arg0, %arg6 : vector<32xf32>
    %7 = rocdl.cvt.scalef32.pk32.f32.fp6 %arg0, %arg6 : vector<32xf32>
    %8 = rocdl.cvt.scalef32.pk32.f16.bf6 %arg0, %arg6 : vector<32xf16>
    %9 = rocdl.cvt.scalef32.pk32.f16.fp6 %arg0, %arg6 : vector<32xf16>
    %10 = rocdl.cvt.scalef32.pk32.bf16.bf6 %arg0, %arg6 : vector<32xbf16>
    %11 = rocdl.cvt.scalef32.pk32.bf16.fp6 %arg0, %arg6 : vector<32xbf16>
    %12 = rocdl.cvt.scalef32.sr.pk32.bf6.f32 %arg2, %arg5, %arg6 : vector<6xi32>
    %13 = rocdl.cvt.scalef32.sr.pk32.fp6.f32 %arg2, %arg5, %arg6 : vector<6xi32>
    %14 = rocdl.cvt.scalef32.sr.pk32.bf6.f16 %arg3, %arg5, %arg6 : vector<6xi32>
    %15 = rocdl.cvt.scalef32.sr.pk32.fp6.f16 %arg3, %arg5, %arg6 : vector<6xi32>
    %16 = rocdl.cvt.scalef32.sr.pk32.bf6.bf16 %arg4, %arg5, %arg6 : vector<6xi32>
    %17 = rocdl.cvt.scalef32.sr.pk32.fp6.bf16 %arg4, %arg5, %arg6 : vector<6xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<6xi32>, vector<16xf32>, vector<32xf32>, vector<32xf16>, vector<32xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_6_bit_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<6xi32>, %arg1: vector<16xf32>, %arg2: vector<32xf32>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: i32, %arg6: f32):
    %0 = "rocdl.cvt.scalef32.2xpk16.bf6.f32"(%arg1, %arg1, %arg6) : (vector<16xf32>, vector<16xf32>, f32) -> vector<6xi32>
    %1 = "rocdl.cvt.scalef32.2xpk16.fp6.f32"(%arg1, %arg1, %arg6) : (vector<16xf32>, vector<16xf32>, f32) -> vector<6xi32>
    %2 = "rocdl.cvt.scalef32.pk32.bf6.f16"(%arg3, %arg6) : (vector<32xf16>, f32) -> vector<6xi32>
    %3 = "rocdl.cvt.scalef32.pk32.fp6.f16"(%arg3, %arg6) : (vector<32xf16>, f32) -> vector<6xi32>
    %4 = "rocdl.cvt.scalef32.pk32.bf6.bf16"(%arg4, %arg6) : (vector<32xbf16>, f32) -> vector<6xi32>
    %5 = "rocdl.cvt.scalef32.pk32.fp6.bf16"(%arg4, %arg6) : (vector<32xbf16>, f32) -> vector<6xi32>
    %6 = "rocdl.cvt.scalef32.pk32.f32.bf6"(%arg0, %arg6) : (vector<6xi32>, f32) -> vector<32xf32>
    %7 = "rocdl.cvt.scalef32.pk32.f32.fp6"(%arg0, %arg6) : (vector<6xi32>, f32) -> vector<32xf32>
    %8 = "rocdl.cvt.scalef32.pk32.f16.bf6"(%arg0, %arg6) : (vector<6xi32>, f32) -> vector<32xf16>
    %9 = "rocdl.cvt.scalef32.pk32.f16.fp6"(%arg0, %arg6) : (vector<6xi32>, f32) -> vector<32xf16>
    %10 = "rocdl.cvt.scalef32.pk32.bf16.bf6"(%arg0, %arg6) : (vector<6xi32>, f32) -> vector<32xbf16>
    %11 = "rocdl.cvt.scalef32.pk32.bf16.fp6"(%arg0, %arg6) : (vector<6xi32>, f32) -> vector<32xbf16>
    %12 = "rocdl.cvt.scalef32.sr.pk32.bf6.f32"(%arg2, %arg5, %arg6) : (vector<32xf32>, i32, f32) -> vector<6xi32>
    %13 = "rocdl.cvt.scalef32.sr.pk32.fp6.f32"(%arg2, %arg5, %arg6) : (vector<32xf32>, i32, f32) -> vector<6xi32>
    %14 = "rocdl.cvt.scalef32.sr.pk32.bf6.f16"(%arg3, %arg5, %arg6) : (vector<32xf16>, i32, f32) -> vector<6xi32>
    %15 = "rocdl.cvt.scalef32.sr.pk32.fp6.f16"(%arg3, %arg5, %arg6) : (vector<32xf16>, i32, f32) -> vector<6xi32>
    %16 = "rocdl.cvt.scalef32.sr.pk32.bf6.bf16"(%arg4, %arg5, %arg6) : (vector<32xbf16>, i32, f32) -> vector<6xi32>
    %17 = "rocdl.cvt.scalef32.sr.pk32.fp6.bf16"(%arg4, %arg5, %arg6) : (vector<32xbf16>, i32, f32) -> vector<6xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
