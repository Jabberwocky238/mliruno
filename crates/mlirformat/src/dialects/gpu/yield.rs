#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.yield`: GPU yield operation
///
/// `gpu.yield` is a special terminator operation for blocks inside regions
/// in gpu ops. It returns values to the immediately enclosing gpu op.
///
/// Example:
///
/// ```mlir
/// gpu.yield %f0, %f1 : f32, f32
/// ```
#[mlir::op(
    "gpu.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("values" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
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
        accept yield_accept_1 {
            input: r#"func.func @warp_constant(%laneid: index) -> (vector<1xf32>) {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (vector<1xf32>) {
    %cst = arith.constant dense<2.0> : vector<32xf32>
    gpu.yield %cst : vector<32xf32>
  }
  return %r : vector<1xf32>
}
"#,
            custom: r#"module {
  func.func @warp_constant(%arg0: index) -> vector<1xf32> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xf32>) {
      %cst = arith.constant dense<2.000000e+00> : vector<32xf32>
      gpu.yield %cst : vector<32xf32>
    }
    return %0 : vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1xf32>, sym_name = "warp_constant"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "arith.constant"() <{value = dense<2.000000e+00> : vector<32xf32>}> : () -> vector<32xf32>
      "gpu.yield"(%1) : (vector<32xf32>) -> ()
    }) : (index) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @warp_propagate_constant_mask(%laneid: index) -> vector<1xi1> {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (vector<1xi1>) {
    %1 = vector.constant_mask [1] : vector<32xi1>
    gpu.yield %1 : vector<32xi1>
  }
  return %r : vector<1xi1>
}
"#,
            custom: r#"module {
  func.func @warp_propagate_constant_mask(%arg0: index) -> vector<1xi1> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xi1>) {
      %1 = vector.constant_mask [1] : vector<32xi1>
      gpu.yield %1 : vector<32xi1>
    }
    return %0 : vector<1xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1xi1>, sym_name = "warp_propagate_constant_mask"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1>}> : () -> vector<32xi1>
      "gpu.yield"(%1) : (vector<32xi1>) -> ()
    }) : (index) -> vector<1xi1>
    "func.return"(%0) : (vector<1xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_cover_0 {
            input: r#"func.func @warp_scf_if_no_yield_distribute(%buffer: memref<128xindex>, %pred : i1)  {
  %laneid = gpu.lane_id
  %c0 = arith.constant 0 : index

  gpu.warp_execute_on_lane_0(%laneid)[32] {
    %seq = vector.step : vector<32xindex>
    scf.if %pred {
      vector.store %seq, %buffer[%c0] : memref<128xindex>, vector<32xindex>
    }
    gpu.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @warp_scf_if_no_yield_distribute(%arg0: memref<128xindex>, %arg1: i1) {
    %0 = gpu.lane_id
    %c0 = arith.constant 0 : index
    gpu.warp_execute_on_lane_0(%0)[32] {
      %1 = vector.step : vector<32xindex>
      scf.if %arg1 {
        vector.store %1, %arg0[%c0] : memref<128xindex>, vector<32xindex>
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128xindex>, i1) -> (), sym_name = "warp_scf_if_no_yield_distribute"}> ({
  ^bb0(%arg0: memref<128xindex>, %arg1: i1):
    %0 = "gpu.lane_id"() : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "gpu.warp_execute_on_lane_0"(%0) <{warp_size = 32 : i64}> ({
      %2 = "vector.step"() : () -> vector<32xindex>
      "scf.if"(%arg1) ({
        "vector.store"(%2, %arg0, %1) : (vector<32xindex>, memref<128xindex>, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
