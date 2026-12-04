#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.f32.fp8`: Scaled convert fp8 from packed vector to f32
///
/// Convert a fp8 byte from `src`, selected by
/// `srcSelIndex`, to f32, multiplying it by the exponent of `scale`.
///
/// The bytes are stored in an `i32`, not a `<4 x i8>`.
#[mlir::op(
    "rocdl.cvt.scalef32.f32.fp8",
    format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("srcSelIndex" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Integer,
            K::Float
        ],
        results = [K::Float]
    ),
    types(
        "src" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::Float(FloatKind::F32)
    )
)]
pub struct CvtScaleF32F32Fp8Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "srcSelIndex", int = "i32")]
    pub src_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_scalef32_f32_fp8_written {
            input: r#"func.func @f(%a0: i32, %a1: f32) {
  %r = "rocdl.cvt.scalef32.f32.fp8"(%a0, %a1) <{srcSelIndex = 0 : i32}> : (i32, f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: f32) {
    %0 = rocdl.cvt.scalef32.f32.fp8 %arg0[0], %arg1 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: f32):
    %0 = "rocdl.cvt.scalef32.f32.fp8"(%arg0, %arg1) <{srcSelIndex = 0 : i32}> : (i32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
