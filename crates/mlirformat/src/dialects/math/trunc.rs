use super::*;

#[mlir::op(
    "math.trunc",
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
pub struct TruncOp<'a> {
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
        accept trunc_accept_0 {
            input: r#"func.func @trunc(%arg0 : f32) {
  %0 = math.trunc %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @trunc(%arg0: f32) {
    %0 = math.trunc %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "trunc"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.trunc"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept trunc_accept_1 {
            input: r#"func.func @fastmath(%arg0 : f32, %arg1 : vector<4xf32>) {
  %0 = math.trunc %arg0 fastmath<fast> : f32
  %1 = math.powf %arg0, %arg0 fastmath<afn> : f32
  %2 = math.sqrt %arg0 fastmath<none> : f32
  %3 = math.fma %arg0, %arg0, %arg0 fastmath<reassoc,nnan,ninf,nsz,arcp,contract,afn> : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @fastmath(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = math.trunc %arg0 fastmath<fast> : f32
    %1 = math.powf %arg0, %arg0 fastmath<afn> : f32
    %2 = math.sqrt %arg0 : f32
    %3 = math.fma %arg0, %arg0, %arg0 fastmath<fast> : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, vector<4xf32>) -> (), sym_name = "fastmath"}> ({
  ^bb0(%arg0: f32, %arg1: vector<4xf32>):
    %0 = "math.trunc"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    %1 = "math.powf"(%arg0, %arg0) <{fastmath = #arith.fastmath<afn>}> : (f32, f32) -> f32
    %2 = "math.sqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %3 = "math.fma"(%arg0, %arg0, %arg0) <{fastmath = #arith.fastmath<fast>}> : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
