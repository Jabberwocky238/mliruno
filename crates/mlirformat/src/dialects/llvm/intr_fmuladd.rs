#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.fmuladd",
    format = "`(` $a `,` $b `,` $c `)` attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct FMulAddOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[slot(res)]
    pub c: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_fmuladd_written {
            input: r#"func.func @f(%a0: f32, %a1: f32, %a2: f32) {
  %r = "llvm.intr.fmuladd"(%a0, %a1, %a2) : (f32, f32, f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32, %arg2: f32) {
    %0 = llvm.intr.fmuladd(%arg0, %arg1, %arg2) : (f32, f32, f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
    %0 = "llvm.intr.fmuladd"(%arg0, %arg1, %arg2) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
