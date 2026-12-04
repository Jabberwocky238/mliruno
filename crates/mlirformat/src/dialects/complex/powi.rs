use super::*;

#[mlir::op(
    "complex.powi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result) `,` type($rhs)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultShape
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "lhs" = Tp::Complex,
        "rhs" = Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        "result" = Tp::Complex
    ),
    matches("all of {lhs, result} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "result"
        ]
    ))
)]
pub struct PowiOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
    pub rhs_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept powi_accept_0 {
            input: r#"func.func @complex_powi(%lhs: complex<f32>, %rhs: i32) -> complex<f32> {
  %pow = complex.powi %lhs, %rhs : complex<f32>, i32
  return %pow : complex<f32>
}
"#,
            custom: r#"module {
  func.func @complex_powi(%arg0: complex<f32>, %arg1: i32) -> complex<f32> {
    %0 = complex.powi %arg0, %arg1 : complex<f32>, i32
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>, i32) -> complex<f32>, sym_name = "complex_powi"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: i32):
    %0 = "complex.powi"(%arg0, %arg1) : (complex<f32>, i32) -> complex<f32>
    "func.return"(%0) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept powi_accept_1 {
            input: r#"func.func @complex_powi_with_fmf(%lhs: complex<f32>, %rhs: i32) -> complex<f32> {
  %pow = complex.powi %lhs, %rhs fastmath<nnan,contract> : complex<f32>, i32
  return %pow : complex<f32>
}
"#,
            custom: r#"module {
  func.func @complex_powi_with_fmf(%arg0: complex<f32>, %arg1: i32) -> complex<f32> {
    %0 = complex.powi %arg0, %arg1 fastmath<nnan,contract> : complex<f32>, i32
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>, i32) -> complex<f32>, sym_name = "complex_powi_with_fmf"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: i32):
    %0 = "complex.powi"(%arg0, %arg1) <{fastmath = #arith.fastmath<nnan,contract>}> : (complex<f32>, i32) -> complex<f32>
    "func.return"(%0) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept powi_accept_2 {
            input: r#"func.func @pow3(%arg0: complex<f32>) -> complex<f32> {
  %c3 = arith.constant 3 : i32
  %0 = complex.powi %arg0, %c3 : complex<f32>, i32
  return %0 : complex<f32>
}

func.func @pow9(%arg0: complex<f32>) -> complex<f32> {
  %c9 = arith.constant 9 : i32
  %0 = complex.powi %arg0, %c9 : complex<f32>, i32
  return %0 : complex<f32>
}
"#,
            custom: r#"module {
  func.func @pow3(%arg0: complex<f32>) -> complex<f32> {
    %c3_i32 = arith.constant 3 : i32
    %0 = complex.powi %arg0, %c3_i32 : complex<f32>, i32
    return %0 : complex<f32>
  }
  func.func @pow9(%arg0: complex<f32>) -> complex<f32> {
    %c9_i32 = arith.constant 9 : i32
    %0 = complex.powi %arg0, %c9_i32 : complex<f32>, i32
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "pow3"}> ({
  ^bb0(%arg1: complex<f32>):
    %2 = "arith.constant"() <{value = 3 : i32}> : () -> i32
    %3 = "complex.powi"(%arg1, %2) : (complex<f32>, i32) -> complex<f32>
    "func.return"(%3) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "pow9"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "arith.constant"() <{value = 9 : i32}> : () -> i32
    %1 = "complex.powi"(%arg0, %0) : (complex<f32>, i32) -> complex<f32>
    "func.return"(%1) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
