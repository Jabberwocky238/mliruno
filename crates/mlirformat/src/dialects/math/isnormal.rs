use super::*;

#[mlir::op(
    "math.isnormal",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
    types(
        "operand" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches("result type has i1 element type and same shape as operands" = With(
        "operand",
        "result",
        Xf::I1Shape
    ))
)]
pub struct IsNormalOp<'a> {
    #[slot(ty)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept isnormal_accept_0 {
            input: r#"func.func @full_example() {
  %neg14fp8 = arith.constant -1.4 : f8E4M3FN
  %abs = math.absf %neg14fp8 : f8E4M3FN

  %twof8E8M0FNU = arith.constant 2.0 : f8E8M0FNU
  %fourf8E8M0FNU = arith.constant 4.0 : f8E8M0FNU
  %eightf8E8M0FNU = arith.constant 8.0 : f8E8M0FNU
  %fma = math.fma %fourf8E8M0FNU, %twof8E8M0FNU, %eightf8E8M0FNU : f8E8M0FNU

  %isinf = math.isinf %neg14fp8 : f8E4M3FN
  %isnan = math.isnan %neg14fp8 : f8E4M3FN
  %isnormal = math.isnormal %neg14fp8 : f8E4M3FN
  %isfinite = math.isfinite %neg14fp8 : f8E4M3FN

  return
}
"#,
            custom: r#"module {
  func.func @full_example() {
    %cst = arith.constant -1.375000e+00 : f8E4M3FN
    %0 = math.absf %cst : f8E4M3FN
    %cst_0 = arith.constant 2.000000e+00 : f8E8M0FNU
    %cst_1 = arith.constant 4.000000e+00 : f8E8M0FNU
    %cst_2 = arith.constant 8.000000e+00 : f8E8M0FNU
    %1 = math.fma %cst_1, %cst_0, %cst_2 : f8E8M0FNU
    %2 = math.isinf %cst : f8E4M3FN
    %3 = math.isnan %cst : f8E4M3FN
    %4 = math.isnormal %cst : f8E4M3FN
    %5 = math.isfinite %cst : f8E4M3FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "full_example"}> ({
    %0 = "arith.constant"() <{value = -1.375000e+00 : f8E4M3FN}> : () -> f8E4M3FN
    %1 = "math.absf"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> f8E4M3FN
    %2 = "arith.constant"() <{value = 2.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %3 = "arith.constant"() <{value = 4.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %4 = "arith.constant"() <{value = 8.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %5 = "math.fma"(%3, %2, %4) <{fastmath = #arith.fastmath<none>}> : (f8E8M0FNU, f8E8M0FNU, f8E8M0FNU) -> f8E8M0FNU
    %6 = "math.isinf"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %7 = "math.isnan"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %8 = "math.isnormal"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %9 = "math.isfinite"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept isnormal_accept_1 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>
} {

  func.func @fpclassify(%x: f32, %v: vector<4xf32>) {
    %0 = math.isfinite %x : f32
    %1 = math.isfinite %v : vector<4xf32>

    %2 = math.isnan %x : f32
    %3 = math.isnan %v : vector<4xf32>

    %4 = math.isinf %x : f32
    %5 = math.isinf %v : vector<4xf32>

    %6 = math.isnormal %x : f32
    %7 = math.isnormal %v : vector<4xf32>

    return
  }

  func.func @ctpop(%i: i32, %iv: vector<4xi32>) {
    %0 = math.ctpop %i : i32
    %1 = math.ctpop %iv : vector<4xi32>
    return
  }

}
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} {
  func.func @fpclassify(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = math.isfinite %arg0 : f32
    %1 = math.isfinite %arg1 : vector<4xf32>
    %2 = math.isnan %arg0 : f32
    %3 = math.isnan %arg1 : vector<4xf32>
    %4 = math.isinf %arg0 : f32
    %5 = math.isinf %arg1 : vector<4xf32>
    %6 = math.isnormal %arg0 : f32
    %7 = math.isnormal %arg1 : vector<4xf32>
    return
  }
  func.func @ctpop(%arg0: i32, %arg1: vector<4xi32>) {
    %0 = math.ctpop %arg0 : i32
    %1 = math.ctpop %arg1 : vector<4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, vector<4xf32>) -> (), sym_name = "fpclassify"}> ({
  ^bb0(%arg2: f32, %arg3: vector<4xf32>):
    %2 = "math.isfinite"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    %3 = "math.isfinite"(%arg3) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    %4 = "math.isnan"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    %5 = "math.isnan"(%arg3) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    %6 = "math.isinf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    %7 = "math.isinf"(%arg3) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    %8 = "math.isnormal"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    %9 = "math.isnormal"(%arg3) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, vector<4xi32>) -> (), sym_name = "ctpop"}> ({
  ^bb0(%arg0: i32, %arg1: vector<4xi32>):
    %0 = "math.ctpop"(%arg0) : (i32) -> i32
    %1 = "math.ctpop"(%arg1) : (vector<4xi32>) -> vector<4xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept isnormal_accept_2 {
            input: r#"func.func @entry() {

  %neg14fp8 = arith.constant dense<[-1.4, -1.4, -1.4, -1.4]> : vector<4xf8E4M3FN>
  %absfp8 = math.absf %neg14fp8 : vector<4xf8E4M3FN>
  vector.print %absfp8 : vector<4xf8E4M3FN>

  %a1_vec = arith.constant dense<[2.0, 2.0, 2.0, 2.0]> : vector<4xf8E4M3FN>
  %b1_vec = arith.constant dense<[4.0, 4.0, 4.0, 4.0]> : vector<4xf8E4M3FN>
  %c1_vec = arith.constant dense<[8.0, 8.0, 8.0, 8.0]> : vector<4xf8E4M3FN>
  %d1_vec = math.fma %a1_vec, %b1_vec, %c1_vec : vector<4xf8E4M3FN>  // not supported by LLVM
  vector.print %d1_vec : vector<4xf8E4M3FN>

  %isinffp8 = math.isinf %neg14fp8 : vector<4xf8E4M3FN>
  vector.print %isinffp8 : vector<4xi1>

  %isnanfp8 = math.isnan %neg14fp8 : vector<4xf8E4M3FN>
  vector.print %isnanfp8 : vector<4xi1>

  %isnormalfp8 = math.isnormal %neg14fp8 : vector<4xf8E4M3FN>
  vector.print %isnormalfp8 : vector<4xi1>

  %isfinitefp8 = math.isfinite %neg14fp8 : vector<4xf8E4M3FN>
  vector.print %isfinitefp8 : vector<4xi1>

  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %cst = arith.constant dense<-1.375000e+00> : vector<4xf8E4M3FN>
    %0 = math.absf %cst : vector<4xf8E4M3FN>
    vector.print %0 : vector<4xf8E4M3FN>
    %cst_0 = arith.constant dense<2.000000e+00> : vector<4xf8E4M3FN>
    %cst_1 = arith.constant dense<4.000000e+00> : vector<4xf8E4M3FN>
    %cst_2 = arith.constant dense<8.000000e+00> : vector<4xf8E4M3FN>
    %1 = math.fma %cst_0, %cst_1, %cst_2 : vector<4xf8E4M3FN>
    vector.print %1 : vector<4xf8E4M3FN>
    %2 = math.isinf %cst : vector<4xf8E4M3FN>
    vector.print %2 : vector<4xi1>
    %3 = math.isnan %cst : vector<4xf8E4M3FN>
    vector.print %3 : vector<4xi1>
    %4 = math.isnormal %cst : vector<4xf8E4M3FN>
    vector.print %4 : vector<4xi1>
    %5 = math.isfinite %cst : vector<4xf8E4M3FN>
    vector.print %5 : vector<4xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = dense<-1.375000e+00> : vector<4xf8E4M3FN>}> : () -> vector<4xf8E4M3FN>
    %1 = "math.absf"(%0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "vector.print"(%1) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf8E4M3FN>) -> ()
    %2 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf8E4M3FN>}> : () -> vector<4xf8E4M3FN>
    %3 = "arith.constant"() <{value = dense<4.000000e+00> : vector<4xf8E4M3FN>}> : () -> vector<4xf8E4M3FN>
    %4 = "arith.constant"() <{value = dense<8.000000e+00> : vector<4xf8E4M3FN>}> : () -> vector<4xf8E4M3FN>
    %5 = "math.fma"(%2, %3, %4) <{fastmath = #arith.fastmath<none>}> : (vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "vector.print"(%5) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf8E4M3FN>) -> ()
    %6 = "math.isinf"(%0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf8E4M3FN>) -> vector<4xi1>
    "vector.print"(%6) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi1>) -> ()
    %7 = "math.isnan"(%0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf8E4M3FN>) -> vector<4xi1>
    "vector.print"(%7) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi1>) -> ()
    %8 = "math.isnormal"(%0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf8E4M3FN>) -> vector<4xi1>
    "vector.print"(%8) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi1>) -> ()
    %9 = "math.isfinite"(%0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf8E4M3FN>) -> vector<4xi1>
    "vector.print"(%9) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
