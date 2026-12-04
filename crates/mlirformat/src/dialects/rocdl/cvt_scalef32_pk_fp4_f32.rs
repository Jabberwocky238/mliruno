#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.fp4.f32`: Scale and convert two f32 values to two packed fp4, updating tied vector
///
/// Convert two single-precision float values, passed in `src0` and `src1`
/// into two fp4 values, dividing them by the expontent part of `scale`
/// before doing so.
///
/// The two scaled values are packed  into a byte.
/// That byte is used to update the `dstSelIndex`th
/// byte of `oldVdst`, which is returned in its entirity.
///
/// Example:
/// ```mlir
/// // Scaled convert two f32 values to packed fp4 in byte 0 of old.
/// %0 = rocdl.cvt.scalef32.pk.fp4.f32 %a, %b, %scale -> %old[0] : i32
/// ```
#[mlir::op(
    "rocdl.cvt.scalef32.pk.fp4.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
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
            K::Float,
            K::Float,
            K::Float
        ],
        results = [K::Integer]
    ),
    types(
        "oldVdst" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "src0" = Tp::Float(FloatKind::F32),
        "src1" = Tp::Float(FloatKind::F32),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct CvtScaleF32PkFp4F32Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstSelIndex", int = "i32")]
    pub dst_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src0_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_pk_fp4_f32_written {
            input: r#"func.func @f(%a0: i32, %a1: f32, %a2: f32, %a3: f32) {
  %r = "rocdl.cvt.scalef32.pk.fp4.f32"(%a0, %a1, %a2, %a3) <{dstSelIndex = 0 : i32}> : (i32, f32, f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32) {
    %0 = rocdl.cvt.scalef32.pk.fp4.f32 %arg1, %arg2, %arg3 -> %arg0[0] : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, f32, f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32):
    %0 = "rocdl.cvt.scalef32.pk.fp4.f32"(%arg0, %arg1, %arg2, %arg3) <{dstSelIndex = 0 : i32}> : (i32, f32, f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
