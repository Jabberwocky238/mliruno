#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.pkrtz`: Convert two f32 input into a vector<2xf16>
///
/// Convert two f32 values into a packed vector<2xf16>.
///
/// Example:
/// ```mlir
/// // Pack two f32 values into a vector<2xf16> with round-to-zero.
/// %0 = rocdl.cvt.pkrtz %a, %b : vector<2xf16>
/// ```
#[mlir::op(
    "rocdl.cvt.pkrtz",
    format = "attr-dict $srcA `,` $srcB `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Float,
        K::Float
    ]),
    types(
        "srcA" = Tp::Float(FloatKind::F32),
        "srcB" = Tp::Float(FloatKind::F32)
    )
)]
pub struct CvtPkRtz<'a> {
    #[slot(src_a_ty, name = "srcA")]
    pub src_a: ValueId,
    #[slot(src_b_ty, name = "srcB")]
    pub src_b: ValueId,
    #[dtype(is = f32)]
    pub src_a_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src_b_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_pkrtz_written {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "rocdl.cvt.pkrtz"(%a0, %a1) : (f32, f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = rocdl.cvt.pkrtz %arg0, %arg1 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "rocdl.cvt.pkrtz"(%arg0, %arg1) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
