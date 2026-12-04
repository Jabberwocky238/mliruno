#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scale.pk8.bf16.fp8`: Scales 8 fp8 and converts them to 8 bf16.
///
/// Available on gfx1250+.
#[mlir::op(
    "rocdl.cvt.scale.pk8.bf16.fp8",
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
                2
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
                8
            )
        ])
    )
)]
pub struct CvtPkScalePk8Bf16Fp8Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "scaleSel", int = "i32")]
    pub scale_sel: Attribute<'a>,
    #[dtype(is = "vector<2xi32>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<8xbf16>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scale_pk8_bf16_fp8_accept_0 {
            input: r#"llvm.func @rocdl.cvt.scale.pk8(%i32: i32, %v2xi32: vector<2xi32>, %scale: i32) {

  %0 =      rocdl.cvt.scale.pk8.f16.fp4 %i32, %scale[0] : vector<8xf16>
  %1 =      rocdl.cvt.scale.pk8.bf16.fp4 %i32, %scale[0] : vector<8xbf16>
  %2 =      rocdl.cvt.scale.pk8.f32.fp4 %i32, %scale[0] : vector<8xf32>

  %3 =      rocdl.cvt.scale.pk8.f16.fp8 %v2xi32, %scale[0] : vector<8xf16>
  %4 =      rocdl.cvt.scale.pk8.bf16.fp8 %v2xi32, %scale[0] : vector<8xbf16>
  %5 =      rocdl.cvt.scale.pk8.f32.fp8 %v2xi32, %scale[0] : vector<8xf32>

  %6 =      rocdl.cvt.scale.pk8.f16.bf8 %v2xi32, %scale[0] : vector<8xf16>
  %7 =      rocdl.cvt.scale.pk8.bf16.bf8 %v2xi32, %scale[0] : vector<8xbf16>
  %8 =      rocdl.cvt.scale.pk8.f32.bf8 %v2xi32, %scale[0] : vector<8xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scale.pk8(%arg0: i32, %arg1: vector<2xi32>, %arg2: i32) {
    %0 = rocdl.cvt.scale.pk8.f16.fp4 %arg0, %arg2[0] : vector<8xf16>
    %1 = rocdl.cvt.scale.pk8.bf16.fp4 %arg0, %arg2[0] : vector<8xbf16>
    %2 = rocdl.cvt.scale.pk8.f32.fp4 %arg0, %arg2[0] : vector<8xf32>
    %3 = rocdl.cvt.scale.pk8.f16.fp8 %arg1, %arg2[0] : vector<8xf16>
    %4 = rocdl.cvt.scale.pk8.bf16.fp8 %arg1, %arg2[0] : vector<8xbf16>
    %5 = rocdl.cvt.scale.pk8.f32.fp8 %arg1, %arg2[0] : vector<8xf32>
    %6 = rocdl.cvt.scale.pk8.f16.bf8 %arg1, %arg2[0] : vector<8xf16>
    %7 = rocdl.cvt.scale.pk8.bf16.bf8 %arg1, %arg2[0] : vector<8xbf16>
    %8 = rocdl.cvt.scale.pk8.f32.bf8 %arg1, %arg2[0] : vector<8xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<2xi32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scale.pk8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<2xi32>, %arg2: i32):
    %0 = "rocdl.cvt.scale.pk8.f16.fp4"(%arg0, %arg2) <{scaleSel = 0 : i32}> : (i32, i32) -> vector<8xf16>
    %1 = "rocdl.cvt.scale.pk8.bf16.fp4"(%arg0, %arg2) <{scaleSel = 0 : i32}> : (i32, i32) -> vector<8xbf16>
    %2 = "rocdl.cvt.scale.pk8.f32.fp4"(%arg0, %arg2) <{scaleSel = 0 : i32}> : (i32, i32) -> vector<8xf32>
    %3 = "rocdl.cvt.scale.pk8.f16.fp8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf16>
    %4 = "rocdl.cvt.scale.pk8.bf16.fp8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xbf16>
    %5 = "rocdl.cvt.scale.pk8.f32.fp8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf32>
    %6 = "rocdl.cvt.scale.pk8.f16.bf8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf16>
    %7 = "rocdl.cvt.scale.pk8.bf16.bf8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xbf16>
    %8 = "rocdl.cvt.scale.pk8.f32.bf8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
