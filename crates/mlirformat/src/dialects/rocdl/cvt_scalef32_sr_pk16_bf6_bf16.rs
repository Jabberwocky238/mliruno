#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.pk16.bf6.bf16`: Scale and convert packed bf16 to packed bf6 with stochastic rounding
///
/// Convert 8 packed bf16 values to packed bf6, multiplying by the exponent part of `scale`
/// before doing so and apply stochastic rounding. This op is for gfx1250+ arch.
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk16.bf6.bf16",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Integer,
            K::Float
        ],
        results = [K::Vector]
    ),
    types(
        "src" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "seed" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                3
            )
        ])
    )
)]
pub struct CvtScaleF32SrPk16Bf6Bf16Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<16xbf16>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<3xi32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_sr_pk16_bf6_bf16_accept_0 {
            input: r#"llvm.func @rocdl.cvt.scalef32.sr.pk16(%v16xf32: vector<16xf32>,
                                     %v16xf16: vector<16xf16>,
                                     %v16xbf16: vector<16xbf16>,
                                     %seed: i32,
                                     %scale: f32) {

  %0 =      rocdl.cvt.scalef32.sr.pk16.fp6.f16 %v16xf16, %seed, %scale : vector<3xi32>
  %1 =      rocdl.cvt.scalef32.sr.pk16.fp6.bf16 %v16xbf16, %seed, %scale : vector<3xi32>
  %2 =      rocdl.cvt.scalef32.sr.pk16.fp6.f32 %v16xf32, %seed, %scale : vector<3xi32>

  %3 =      rocdl.cvt.scalef32.sr.pk16.bf6.f16 %v16xf16, %seed, %scale : vector<3xi32>
  %4 =      rocdl.cvt.scalef32.sr.pk16.bf6.bf16 %v16xbf16, %seed, %scale : vector<3xi32>
  %5 =      rocdl.cvt.scalef32.sr.pk16.bf6.f32 %v16xf32, %seed, %scale : vector<3xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scalef32.sr.pk16(%arg0: vector<16xf32>, %arg1: vector<16xf16>, %arg2: vector<16xbf16>, %arg3: i32, %arg4: f32) {
    %0 = rocdl.cvt.scalef32.sr.pk16.fp6.f16 %arg1, %arg3, %arg4 : vector<3xi32>
    %1 = rocdl.cvt.scalef32.sr.pk16.fp6.bf16 %arg2, %arg3, %arg4 : vector<3xi32>
    %2 = rocdl.cvt.scalef32.sr.pk16.fp6.f32 %arg0, %arg3, %arg4 : vector<3xi32>
    %3 = rocdl.cvt.scalef32.sr.pk16.bf6.f16 %arg1, %arg3, %arg4 : vector<3xi32>
    %4 = rocdl.cvt.scalef32.sr.pk16.bf6.bf16 %arg2, %arg3, %arg4 : vector<3xi32>
    %5 = rocdl.cvt.scalef32.sr.pk16.bf6.f32 %arg0, %arg3, %arg4 : vector<3xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<16xf32>, vector<16xf16>, vector<16xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scalef32.sr.pk16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xf32>, %arg1: vector<16xf16>, %arg2: vector<16xbf16>, %arg3: i32, %arg4: f32):
    %0 = "rocdl.cvt.scalef32.sr.pk16.fp6.f16"(%arg1, %arg3, %arg4) : (vector<16xf16>, i32, f32) -> vector<3xi32>
    %1 = "rocdl.cvt.scalef32.sr.pk16.fp6.bf16"(%arg2, %arg3, %arg4) : (vector<16xbf16>, i32, f32) -> vector<3xi32>
    %2 = "rocdl.cvt.scalef32.sr.pk16.fp6.f32"(%arg0, %arg3, %arg4) : (vector<16xf32>, i32, f32) -> vector<3xi32>
    %3 = "rocdl.cvt.scalef32.sr.pk16.bf6.f16"(%arg1, %arg3, %arg4) : (vector<16xf16>, i32, f32) -> vector<3xi32>
    %4 = "rocdl.cvt.scalef32.sr.pk16.bf6.bf16"(%arg2, %arg3, %arg4) : (vector<16xbf16>, i32, f32) -> vector<3xi32>
    %5 = "rocdl.cvt.scalef32.sr.pk16.bf6.f32"(%arg0, %arg3, %arg4) : (vector<16xf32>, i32, f32) -> vector<3xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
