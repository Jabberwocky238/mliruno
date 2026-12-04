#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk8.bf8.bf16`: Scale and convert packed bf16 to packed bf8
///
/// Convert 8 packed bf16 values to packed bf8, multiplying by the exponent part of `scale`
/// before doing so. This op is for gfx1250+ arch.
#[mlir::op(
    "rocdl.cvt.scalef32.pk8.bf8.bf16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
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
                8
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
                2
            )
        ])
    )
)]
pub struct CvtScaleF32Pk8Bf8Bf16Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<8xbf16>")]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xi32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_pk8_bf8_bf16_accept_0 {
            input: r#"llvm.func @rocdl.cvt.scalef32.pk8(%v8xf32: vector<8xf32>,
                                  %v8xf16: vector<8xf16>,
                                  %v8xbf16: vector<8xbf16>,
                                  %scale: f32) {

  %0 =      rocdl.cvt.scalef32.pk8.fp8.f32 %v8xf32, %scale : vector<2xi32>
  %1 =      rocdl.cvt.scalef32.pk8.bf8.f32 %v8xf32, %scale : vector<2xi32>
  %2 =      rocdl.cvt.scalef32.pk8.fp4.f32 %v8xf32, %scale : i32

  %3 =      rocdl.cvt.scalef32.pk8.fp8.f16 %v8xf16, %scale : vector<2xi32>
  %4 =      rocdl.cvt.scalef32.pk8.bf8.f16 %v8xf16, %scale : vector<2xi32>
  %5 =      rocdl.cvt.scalef32.pk8.fp4.f16 %v8xf16, %scale : i32

  %6 =      rocdl.cvt.scalef32.pk8.fp8.bf16 %v8xbf16, %scale : vector<2xi32>
  %7 =      rocdl.cvt.scalef32.pk8.bf8.bf16 %v8xbf16, %scale : vector<2xi32>
  %8 =      rocdl.cvt.scalef32.pk8.fp4.bf16 %v8xbf16, %scale : i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scalef32.pk8(%arg0: vector<8xf32>, %arg1: vector<8xf16>, %arg2: vector<8xbf16>, %arg3: f32) {
    %0 = rocdl.cvt.scalef32.pk8.fp8.f32 %arg0, %arg3 : vector<2xi32>
    %1 = rocdl.cvt.scalef32.pk8.bf8.f32 %arg0, %arg3 : vector<2xi32>
    %2 = rocdl.cvt.scalef32.pk8.fp4.f32 %arg0, %arg3 : i32
    %3 = rocdl.cvt.scalef32.pk8.fp8.f16 %arg1, %arg3 : vector<2xi32>
    %4 = rocdl.cvt.scalef32.pk8.bf8.f16 %arg1, %arg3 : vector<2xi32>
    %5 = rocdl.cvt.scalef32.pk8.fp4.f16 %arg1, %arg3 : i32
    %6 = rocdl.cvt.scalef32.pk8.fp8.bf16 %arg2, %arg3 : vector<2xi32>
    %7 = rocdl.cvt.scalef32.pk8.bf8.bf16 %arg2, %arg3 : vector<2xi32>
    %8 = rocdl.cvt.scalef32.pk8.fp4.bf16 %arg2, %arg3 : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xf32>, vector<8xf16>, vector<8xbf16>, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scalef32.pk8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<8xf16>, %arg2: vector<8xbf16>, %arg3: f32):
    %0 = "rocdl.cvt.scalef32.pk8.fp8.f32"(%arg0, %arg3) : (vector<8xf32>, f32) -> vector<2xi32>
    %1 = "rocdl.cvt.scalef32.pk8.bf8.f32"(%arg0, %arg3) : (vector<8xf32>, f32) -> vector<2xi32>
    %2 = "rocdl.cvt.scalef32.pk8.fp4.f32"(%arg0, %arg3) : (vector<8xf32>, f32) -> i32
    %3 = "rocdl.cvt.scalef32.pk8.fp8.f16"(%arg1, %arg3) : (vector<8xf16>, f32) -> vector<2xi32>
    %4 = "rocdl.cvt.scalef32.pk8.bf8.f16"(%arg1, %arg3) : (vector<8xf16>, f32) -> vector<2xi32>
    %5 = "rocdl.cvt.scalef32.pk8.fp4.f16"(%arg1, %arg3) : (vector<8xf16>, f32) -> i32
    %6 = "rocdl.cvt.scalef32.pk8.fp8.bf16"(%arg2, %arg3) : (vector<8xbf16>, f32) -> vector<2xi32>
    %7 = "rocdl.cvt.scalef32.pk8.bf8.bf16"(%arg2, %arg3) : (vector<8xbf16>, f32) -> vector<2xi32>
    %8 = "rocdl.cvt.scalef32.pk8.fp4.bf16"(%arg2, %arg3) : (vector<8xbf16>, f32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
