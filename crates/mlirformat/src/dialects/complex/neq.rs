use super::*;

#[mlir::op(
    "complex.neq",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise
    ),
    effects(),
    kinds(results = [K::Integer]),
    types(
        "lhs" = Tp::Complex,
        "rhs" = Tp::Complex,
        "result" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    ),
    matches("all of {lhs, rhs} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs"
        ]
    ))
)]
pub struct NotEqualOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept neq_accept_0 {
            input: r#"func.func @complex_neq(%lhs: complex<f32>, %rhs: complex<f32>) -> i1 {
  %0 = complex.neq %lhs, %rhs : complex<f32>
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @complex_neq(%arg0: complex<f32>, %arg1: complex<f32>) -> i1 {
    %0 = complex.neq %arg0, %arg1 : complex<f32>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> i1, sym_name = "complex_neq"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: complex<f32>):
    %0 = "complex.neq"(%arg0, %arg1) : (complex<f32>, complex<f32>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept neq_accept_1 {
            input: r#"func.func @complex_neq(%lhs: complex<f32>, %rhs: complex<f32>) -> i1 {
  %neq = complex.neq %lhs, %rhs: complex<f32>
  return %neq : i1
}
"#,
            custom: r#"module {
  func.func @complex_neq(%arg0: complex<f32>, %arg1: complex<f32>) -> i1 {
    %0 = complex.neq %arg0, %arg1 : complex<f32>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> i1, sym_name = "complex_neq"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: complex<f32>):
    %0 = "complex.neq"(%arg0, %arg1) : (complex<f32>, complex<f32>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept neq_accept_2 {
            input: r#"func.func @complex_abs(%arg: complex<f32>) -> f32 {
  %abs = complex.abs %arg: complex<f32>
  return %abs : f32
}


func.func @complex_eq(%lhs: complex<f32>, %rhs: complex<f32>) -> i1 {
  %eq = complex.eq %lhs, %rhs: complex<f32>
  return %eq : i1
}

func.func @complex_neq(%lhs: complex<f32>, %rhs: complex<f32>) -> i1 {
  %neq = complex.neq %lhs, %rhs: complex<f32>
  return %neq : i1
}
"#,
            custom: r#"module {
  func.func @complex_abs(%arg0: complex<f32>) -> f32 {
    %0 = complex.abs %arg0 : complex<f32>
    return %0 : f32
  }
  func.func @complex_eq(%arg0: complex<f32>, %arg1: complex<f32>) -> i1 {
    %0 = complex.eq %arg0, %arg1 : complex<f32>
    return %0 : i1
  }
  func.func @complex_neq(%arg0: complex<f32>, %arg1: complex<f32>) -> i1 {
    %0 = complex.neq %arg0, %arg1 : complex<f32>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> f32, sym_name = "complex_abs"}> ({
  ^bb0(%arg4: complex<f32>):
    %2 = "complex.abs"(%arg4) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> i1, sym_name = "complex_eq"}> ({
  ^bb0(%arg2: complex<f32>, %arg3: complex<f32>):
    %1 = "complex.eq"(%arg2, %arg3) : (complex<f32>, complex<f32>) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> i1, sym_name = "complex_neq"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: complex<f32>):
    %0 = "complex.neq"(%arg0, %arg1) : (complex<f32>, complex<f32>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
