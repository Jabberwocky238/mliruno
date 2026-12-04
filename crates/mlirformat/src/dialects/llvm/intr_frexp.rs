#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.frexp",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct FractionExpOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_frexp_written {
            input: r#"func.func @f(%a0: f32) {
  %r = "llvm.intr.frexp"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = llvm.intr.frexp(%arg0) : (f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.intr.frexp"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
