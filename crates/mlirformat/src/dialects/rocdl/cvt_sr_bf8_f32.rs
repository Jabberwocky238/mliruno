#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.sr.bf8.f32`: Convert f32 to bf8, stochiastic rounding
///
/// Convert `srcA` to bf8, adding the rounding factor from `srcB`,
/// and store into the `byteSel`th byte of `old`, preserving the others.
///
/// Example:
/// ```mlir
/// // Stochastic rounding convert f32 to bf8 in byte 2 of old.
/// %0 = rocdl.cvt.sr.bf8.f32 %val, %stoch -> %old[2] : i32
/// ```
#[mlir::op(
    "rocdl.cvt.sr.bf8.f32",
    format = "attr-dict $srcA `,` $srcB `->` $old `[` $byteSel `]` `:` type($res)",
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
    kinds(operands = [
        K::Float,
        K::Integer,
        K::Integer
    ]),
    types(
        "srcA" = Tp::Float(FloatKind::F32),
        "srcB" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "old" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct CvtSrBf8F32Op<'a> {
    #[slot(src_a_ty, name = "srcA")]
    pub src_a: ValueId,
    #[slot(src_b_ty, name = "srcB")]
    pub src_b: ValueId,
    #[slot(old_ty)]
    pub old: ValueId,
    #[attr(name = "byteSel", int = "i32")]
    pub byte_sel: Attribute<'a>,
    #[dtype(is = f32)]
    pub src_a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src_b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub old_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cvt_sr_bf8_f32_written {
            input: r#"func.func @f(%a0: f32, %a1: i32, %a2: i32) {
  %r = "rocdl.cvt.sr.bf8.f32"(%a0, %a1, %a2) <{byteSel = 0 : i32}> : (f32, i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: i32, %arg2: i32) {
    %0 = rocdl.cvt.sr.bf8.f32 %arg0, %arg1 -> %arg2[0] : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: i32, %arg2: i32):
    %0 = "rocdl.cvt.sr.bf8.f32"(%arg0, %arg1, %arg2) <{byteSel = 0 : i32}> : (f32, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
