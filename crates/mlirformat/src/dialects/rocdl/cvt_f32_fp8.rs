#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.f32.fp8`: Convert fp8 to f32
///
/// Convert 8-bit fp8 value from the `byteSel`th bit of `srcA` to fp32.
///
/// Example:
/// ```mlir
/// // Convert fp8 byte 0 to f32.
/// %0 = rocdl.cvt.f32.fp8 %src[0] : f32
/// ```
#[mlir::op(
    "rocdl.cvt.f32.fp8",
    format = "attr-dict $srcA `[` $byteSel `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("byteSel" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [K::Integer]),
    types("srcA" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct CvtF32Fp8Op<'a> {
    #[slot(src_a_ty, name = "srcA")]
    pub src_a: ValueId,
    #[attr(name = "byteSel", int = "i32")]
    pub byte_sel: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_a_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_f32_fp8_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "rocdl.cvt.f32.fp8"(%a0) <{byteSel = 0 : i32}> : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = rocdl.cvt.f32.fp8 %arg0[0] : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "rocdl.cvt.f32.fp8"(%arg0) <{byteSel = 0 : i32}> : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
