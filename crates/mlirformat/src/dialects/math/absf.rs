use super::*;

#[mlir::op(
    "math.absf",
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
pub struct AbsF<'a> {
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
        accept absf_accept_0 {
            input: r#"func.func @unsupported_fp_type(%arg0: f4E2M1FN, %arg1: f4E2M1FN, %arg2: f4E2M1FN) {
  %0 = math.absf %arg0 : f4E2M1FN
  %1 = math.cos %arg0 : f4E2M1FN
  %2 = math.fma %arg1, %arg1, %arg2 : f4E2M1FN
  return
}
"#,
            custom: r#"module {
  func.func @unsupported_fp_type(%arg0: f4E2M1FN, %arg1: f4E2M1FN, %arg2: f4E2M1FN) {
    %0 = math.absf %arg0 : f4E2M1FN
    %1 = math.cos %arg0 : f4E2M1FN
    %2 = math.fma %arg1, %arg1, %arg2 : f4E2M1FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f4E2M1FN, f4E2M1FN, f4E2M1FN) -> (), sym_name = "unsupported_fp_type"}> ({
  ^bb0(%arg0: f4E2M1FN, %arg1: f4E2M1FN, %arg2: f4E2M1FN):
    %0 = "math.absf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f4E2M1FN) -> f4E2M1FN
    %1 = "math.cos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f4E2M1FN) -> f4E2M1FN
    %2 = "math.fma"(%arg1, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (f4E2M1FN, f4E2M1FN, f4E2M1FN) -> f4E2M1FN
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept absf_accept_1 {
            input: r#"func.func @map_unary_memref(%input: memref<64xf32>, %init: memref<64xf32>) {
   linalg.map
      ins(%input:memref<64xf32>)
      outs(%init:memref<64xf32>)
      (%input_elem: f32, %out: f32) {
        %0 = math.absf %input_elem: f32
        linalg.yield %0: f32
      }
  func.return
}
"#,
            custom: r#"module {
  func.func @map_unary_memref(%arg0: memref<64xf32>, %arg1: memref<64xf32>) {
    linalg.map { math.absf } ins(%arg0 : memref<64xf32>) outs(%arg1 : memref<64xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>, memref<64xf32>) -> (), sym_name = "map_unary_memref"}> ({
  ^bb0(%arg0: memref<64xf32>, %arg1: memref<64xf32>):
    "linalg.map"(%arg0, %arg1) ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "math.absf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<64xf32>, memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept absf_accept_2 {
            input: r#"func.func @materialize_different_dialect() -> (f32, f32) {
  %0 = arith.constant -1.0 : f32 loc("materialize_different_dialect":0:0)
  %1 = math.absf %0 : f32 loc("materialize_different_dialect":1:0)
  %2 = arith.constant 1.0 : f32 loc("materialize_different_dialect":2:0)

  return %1, %2: f32, f32
}
"#,
            custom: r#"module {
  func.func @materialize_different_dialect() -> (f32, f32) {
    %cst = arith.constant -1.000000e+00 : f32
    %0 = math.absf %cst : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    return %0, %cst_0 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (f32, f32), sym_name = "materialize_different_dialect"}> ({
    %0 = "arith.constant"() <{value = -1.000000e+00 : f32}> : () -> f32
    %1 = "math.absf"(%0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    "func.return"(%1, %2) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
