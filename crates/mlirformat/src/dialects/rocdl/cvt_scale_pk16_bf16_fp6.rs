#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scale.pk16.bf16.fp6`: Scales 16 fp6 and converts them to 16 bf16.
///
/// Available on gfx1250+.
#[mlir::op(
    "rocdl.cvt.scale.pk16.bf16.fp6",
    format = "attr-dict $src `,` $scale `[` $scaleSel `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("scaleSel" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Vector,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types(
        "src" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                3
            )
        ]),
        "scale" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ])
    )
)]
pub struct CvtPkScalePk16Bf16Fp6Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "scaleSel", int = "i32")]
    pub scale_sel: Attribute<'a>,
    #[dtype(is = "vector<3xi32>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<16xbf16>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scale_pk16_bf16_fp6_accept_0 {
            input: r#"llvm.func @rocdl.cvt.scale.pk16(%v3xi32: vector<3xi32>, %scale:i32) {

  %0 =      rocdl.cvt.scale.pk16.f16.fp6 %v3xi32, %scale[0] : vector<16xf16>
  %1 =      rocdl.cvt.scale.pk16.bf16.fp6 %v3xi32, %scale[0] : vector<16xbf16>
  %2 =      rocdl.cvt.scale.pk16.f32.fp6 %v3xi32, %scale[0] : vector<16xf32>

  %3 =      rocdl.cvt.scale.pk16.f16.bf6 %v3xi32, %scale[0] : vector<16xf16>
  %4 =      rocdl.cvt.scale.pk16.bf16.bf6 %v3xi32, %scale[0] : vector<16xbf16>
  %5 =      rocdl.cvt.scale.pk16.f32.bf6 %v3xi32, %scale[0] : vector<16xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scale.pk16(%arg0: vector<3xi32>, %arg1: i32) {
    %0 = rocdl.cvt.scale.pk16.f16.fp6 %arg0, %arg1[0] : vector<16xf16>
    %1 = rocdl.cvt.scale.pk16.bf16.fp6 %arg0, %arg1[0] : vector<16xbf16>
    %2 = rocdl.cvt.scale.pk16.f32.fp6 %arg0, %arg1[0] : vector<16xf32>
    %3 = rocdl.cvt.scale.pk16.f16.bf6 %arg0, %arg1[0] : vector<16xf16>
    %4 = rocdl.cvt.scale.pk16.bf16.bf6 %arg0, %arg1[0] : vector<16xbf16>
    %5 = rocdl.cvt.scale.pk16.f32.bf6 %arg0, %arg1[0] : vector<16xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<3xi32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scale.pk16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<3xi32>, %arg1: i32):
    %0 = "rocdl.cvt.scale.pk16.f16.fp6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf16>
    %1 = "rocdl.cvt.scale.pk16.bf16.fp6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xbf16>
    %2 = "rocdl.cvt.scale.pk16.f32.fp6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf32>
    %3 = "rocdl.cvt.scale.pk16.f16.bf6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf16>
    %4 = "rocdl.cvt.scale.pk16.bf16.bf6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xbf16>
    %5 = "rocdl.cvt.scale.pk16.f32.bf6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
