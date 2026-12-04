#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.fminimum",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath")),
    kinds(operands = [K::Vector]),
    types("in" = Tp::Elem(&Tp::AnyFloat))
)]
pub struct vector_reduce_fminimum<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vector_reduce_fminimum_written {
            input: r#"func.func @f(%a0: vector<4xf32>) {
  %r = "llvm.intr.vector.reduce.fminimum"(%a0) : (vector<4xf32>) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>) {
    %0 = llvm.intr.vector.reduce.fminimum(%arg0) : (vector<4xf32>) -> vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "llvm.intr.vector.reduce.fminimum"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
