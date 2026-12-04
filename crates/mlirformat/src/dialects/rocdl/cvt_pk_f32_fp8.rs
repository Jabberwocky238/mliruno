#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.pk.f32.fp8`: Convert packed fp8 to packed f32
///
/// Convert `src` based on $wordSel to packed fp32.
///
/// Example:
/// ```mlir
/// // Unpack fp8 word to packed f32.
/// %0 = rocdl.cvt.pk.f32.fp8 %src[false] : vector<2xf32>
/// ```
#[mlir::op(
    "rocdl.cvt.pk.f32.fp8",
    format = "attr-dict $src `[` $wordSel `]` `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("wordSel" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [K::Integer]),
    types("src" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct CvtPkF32Fp8Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(name = "wordSel", int = "i1")]
    pub word_sel: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_pk_f32_fp8_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "rocdl.cvt.pk.f32.fp8"(%a0) <{wordSel = 0 : i1}> : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = rocdl.cvt.pk.f32.fp8 %arg0[false] : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "rocdl.cvt.pk.f32.fp8"(%arg0) <{wordSel = false}> : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
