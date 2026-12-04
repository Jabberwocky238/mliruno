#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vector.reduce.fmul",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath")),
    kinds(operands = [
        K::Float,
        K::Vector
    ]),
    types(
        "start_value" = Tp::AnyFloat,
        "input" = Tp::Elem(&Tp::AnyFloat)
    )
)]
pub struct vector_reduce_fmul<'a> {
    #[slot(start_value_ty)]
    pub start_value: ValueId,
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub start_value_ty: Type<'a>,
    pub input_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vector_reduce_fmul_written {
            input: r#"func.func @f(%a0: f32, %a1: vector<4xf32>) {
  %r = "llvm.intr.vector.reduce.fmul"(%a0, %a1) : (f32, vector<4xf32>) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = "llvm.intr.vector.reduce.fmul"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: vector<4xf32>):
    %0 = "llvm.intr.vector.reduce.fmul"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
