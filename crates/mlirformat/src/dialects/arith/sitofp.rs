use super::*;

#[mlir::op(
    "arith.sitofp",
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
        ]),
        "out" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct SIToFP<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for SIToFP<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_int_width(a).is_some() && crate::cast_float_width(b).is_some())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sitofp_accept_0 {
            input: r#"func.func @sitofp(%arg0 : i32, %arg1 : i64) {
  %0 = arith.sitofp %arg0: i32 to f32
  %1 = arith.sitofp %arg0: i32 to f64
  %2 = arith.sitofp %arg1: i64 to f32
  %3 = arith.sitofp %arg1: i64 to f64
  return
}
"#,
            custom: r#"module {
  func.func @sitofp(%arg0: i32, %arg1: i64) {
    %0 = arith.sitofp %arg0 : i32 to f32
    %1 = arith.sitofp %arg0 : i32 to f64
    %2 = arith.sitofp %arg1 : i64 to f32
    %3 = arith.sitofp %arg1 : i64 to f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i64) -> (), sym_name = "sitofp"}> ({
  ^bb0(%arg0: i32, %arg1: i64):
    %0 = "arith.sitofp"(%arg0) : (i32) -> f32
    %1 = "arith.sitofp"(%arg0) : (i32) -> f64
    %2 = "arith.sitofp"(%arg1) : (i64) -> f32
    %3 = "arith.sitofp"(%arg1) : (i64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sitofp_accept_1 {
            input: r#"func.func @warp_propagate_cast(%laneid : index, %i : i32) -> (f32) {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (f32) {
    %casted = arith.sitofp %i : i32 to f32
    gpu.yield %casted : f32
  }
  return %r : f32
}
"#,
            custom: r#"module {
  func.func @warp_propagate_cast(%arg0: index, %arg1: i32) -> f32 {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (f32) {
      %1 = arith.sitofp %arg1 : i32 to f32
      gpu.yield %1 : f32
    }
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, i32) -> f32, sym_name = "warp_propagate_cast"}> ({
  ^bb0(%arg0: index, %arg1: i32):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "arith.sitofp"(%arg1) : (i32) -> f32
      "gpu.yield"(%1) : (f32) -> ()
    }) : (index) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sitofp_accept_2 {
            input: r#"func.func @fold_unit_dim_sitofp(%vec : vector<8x[2]x1xi8>) -> vector<8x[2]xf32> {
   %sc_vec_0 = vector.shape_cast %vec : vector<8x[2]x1xi8> to vector<1x8x[2]xi8>
   %add = arith.sitofp %sc_vec_0 : vector<1x8x[2]xi8> to vector<1x8x[2]xf32>
   %res = vector.shape_cast %add : vector<1x8x[2]xf32> to vector<8x[2]xf32>
   return %res : vector<8x[2]xf32>
}
"#,
            custom: r#"module {
  func.func @fold_unit_dim_sitofp(%arg0: vector<8x[2]x1xi8>) -> vector<8x[2]xf32> {
    %0 = vector.shape_cast %arg0 : vector<8x[2]x1xi8> to vector<1x8x[2]xi8>
    %1 = arith.sitofp %0 : vector<1x8x[2]xi8> to vector<1x8x[2]xf32>
    %2 = vector.shape_cast %1 : vector<1x8x[2]xf32> to vector<8x[2]xf32>
    return %2 : vector<8x[2]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8x[2]x1xi8>) -> vector<8x[2]xf32>, sym_name = "fold_unit_dim_sitofp"}> ({
  ^bb0(%arg0: vector<8x[2]x1xi8>):
    %0 = "vector.shape_cast"(%arg0) : (vector<8x[2]x1xi8>) -> vector<1x8x[2]xi8>
    %1 = "arith.sitofp"(%0) : (vector<1x8x[2]xi8>) -> vector<1x8x[2]xf32>
    %2 = "vector.shape_cast"(%1) : (vector<1x8x[2]xf32>) -> vector<8x[2]xf32>
    "func.return"(%2) : (vector<8x[2]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
