use super::*;

#[mlir::op(
    "arith.fptosi",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultShape,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    types(
        "in" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "out" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ])
        ])
    )
)]
pub struct FPToSI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for FPToSI<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_float_width(a).is_some() && crate::cast_int_width(b).is_some())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fptosi_accept_0 {
            input: r#"func.func @fptosi(%arg0 : f32, %arg1 : f64) {
  %0 = arith.fptosi %arg0: f32 to i32
  %1 = arith.fptosi %arg0: f32 to i64
  %2 = arith.fptosi %arg1: f64 to i32
  %3 = arith.fptosi %arg1: f64 to i64
  return
}
"#,
            custom: r#"module {
  func.func @fptosi(%arg0: f32, %arg1: f64) {
    %0 = arith.fptosi %arg0 : f32 to i32
    %1 = arith.fptosi %arg0 : f32 to i64
    %2 = arith.fptosi %arg1 : f64 to i32
    %3 = arith.fptosi %arg1 : f64 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f64) -> (), sym_name = "fptosi"}> ({
  ^bb0(%arg0: f32, %arg1: f64):
    %0 = "arith.fptosi"(%arg0) : (f32) -> i32
    %1 = "arith.fptosi"(%arg0) : (f32) -> i64
    %2 = "arith.fptosi"(%arg1) : (f64) -> i32
    %3 = "arith.fptosi"(%arg1) : (f64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fptosi_accept_1 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_unary(%arg0: f64) -> i64 {
  %r = sparse_tensor.unary %arg0 : f64 to i64
    present={
      ^bb0(%x: f64):
        %ret = arith.fptosi %x : f64 to i64
        sparse_tensor.yield %ret : i64
    }
    absent={}
  return %r : i64
}
"#,
            custom: r#"module {
  func.func @sparse_unary(%arg0: f64) -> i64 {
    %0 = sparse_tensor.unary %arg0 : f64 to i64
     present = {
    ^bb0(%arg1: f64):
      %1 = arith.fptosi %arg1 : f64 to i64
      sparse_tensor.yield %1 : i64
    }
     absent = {
    }
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> i64, sym_name = "sparse_unary"}> ({
  ^bb0(%arg0: f64):
    %0 = "sparse_tensor.unary"(%arg0) ({
    ^bb0(%arg1: f64):
      %1 = "arith.fptosi"(%arg1) : (f64) -> i64
      "sparse_tensor.yield"(%1) : (i64) -> ()
    }, {
    }) : (f64) -> i64
    "func.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fptosi_accept_2 {
            input: r#"func.func @fptosi_vector(%arg0 : vector<2xf16>, %arg1 : vector<2xf32>, %arg2 : vector<2xf64>) {
  %0 = arith.fptosi %arg0: vector<2xf16> to vector<2xi32>
  %1 = arith.fptosi %arg0: vector<2xf16> to vector<2xi64>
  %2 = arith.fptosi %arg1: vector<2xf32> to vector<2xi32>
  %3 = arith.fptosi %arg1: vector<2xf32> to vector<2xi64>
  %4 = arith.fptosi %arg2: vector<2xf64> to vector<2xi32>
  %5 = arith.fptosi %arg2: vector<2xf64> to vector<2xi64>
  return
}
"#,
            custom: r#"module {
  func.func @fptosi_vector(%arg0: vector<2xf16>, %arg1: vector<2xf32>, %arg2: vector<2xf64>) {
    %0 = arith.fptosi %arg0 : vector<2xf16> to vector<2xi32>
    %1 = arith.fptosi %arg0 : vector<2xf16> to vector<2xi64>
    %2 = arith.fptosi %arg1 : vector<2xf32> to vector<2xi32>
    %3 = arith.fptosi %arg1 : vector<2xf32> to vector<2xi64>
    %4 = arith.fptosi %arg2 : vector<2xf64> to vector<2xi32>
    %5 = arith.fptosi %arg2 : vector<2xf64> to vector<2xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf32>, vector<2xf64>) -> (), sym_name = "fptosi_vector"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf32>, %arg2: vector<2xf64>):
    %0 = "arith.fptosi"(%arg0) : (vector<2xf16>) -> vector<2xi32>
    %1 = "arith.fptosi"(%arg0) : (vector<2xf16>) -> vector<2xi64>
    %2 = "arith.fptosi"(%arg1) : (vector<2xf32>) -> vector<2xi32>
    %3 = "arith.fptosi"(%arg1) : (vector<2xf32>) -> vector<2xi64>
    %4 = "arith.fptosi"(%arg2) : (vector<2xf64>) -> vector<2xi32>
    %5 = "arith.fptosi"(%arg2) : (vector<2xf64>) -> vector<2xi64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
