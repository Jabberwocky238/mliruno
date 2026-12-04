#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.powi",
    format = "`(` $val `,` $power `)` attr-dict `:` functional-type($val $power, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath")),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types("power" = Tp::Int(
        None,
        Some(Sign::Signless)
    ))
)]
pub struct PowIOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(power_ty)]
    pub power: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub val_ty: Type<'a>,
    pub power_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_powi_written {
            input: r#"func.func @f(%a0: f32, %a1: i32) {
  %r = "llvm.intr.powi"(%a0, %a1) : (f32, i32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: i32) {
    %0 = llvm.intr.powi(%arg0, %arg1) : (f32, i32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "llvm.intr.powi"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
