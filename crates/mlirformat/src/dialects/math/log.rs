use super::*;

#[mlir::op(
    "math.log",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultType,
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
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct LogOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept log_accept_0 {
            input: r#"func.func @log_fixed(%a: vector<8 x f32>, %rvl: i64) -> vector<8 x f32> {
  %res = math.log %a : vector<8 x f32>
  return %res : vector<8 x f32>
}
"#,
            custom: r#"module {
  func.func @log_fixed(%arg0: vector<8xf32>, %arg1: i64) -> vector<8xf32> {
    %0 = math.log %arg0 : vector<8xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>, i64) -> vector<8xf32>, sym_name = "log_fixed"}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: i64):
    %0 = "math.log"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept log_accept_1 {
            input: r#"func.func @log(%a: vector<[8] x f32>, %rvl: i64) -> vector<[8] x f32> {
  %res = math.log %a : vector<[8] x f32>
  return %res : vector<[8] x f32>
}
"#,
            custom: r#"module {
  func.func @log(%arg0: vector<[8]xf32>, %arg1: i64) -> vector<[8]xf32> {
    %0 = math.log %arg0 : vector<[8]xf32>
    return %0 : vector<[8]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf32>, i64) -> vector<[8]xf32>, sym_name = "log"}> ({
  ^bb0(%arg0: vector<[8]xf32>, %arg1: i64):
    %0 = "math.log"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<[8]xf32>) -> vector<[8]xf32>
    "func.return"(%0) : (vector<[8]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept log_accept_2 {
            input: r#"func.func @log_req_legalization(%a: vector<[32] x f32>, %rvl: i64) -> vector<[32] x f32> {
  %res = math.log %a : vector<[32] x f32>
  return %res : vector<[32] x f32>
}
"#,
            custom: r#"module {
  func.func @log_req_legalization(%arg0: vector<[32]xf32>, %arg1: i64) -> vector<[32]xf32> {
    %0 = math.log %arg0 : vector<[32]xf32>
    return %0 : vector<[32]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[32]xf32>, i64) -> vector<[32]xf32>, sym_name = "log_req_legalization"}> ({
  ^bb0(%arg0: vector<[32]xf32>, %arg1: i64):
    %0 = "math.log"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<[32]xf32>) -> vector<[32]xf32>
    "func.return"(%0) : (vector<[32]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
