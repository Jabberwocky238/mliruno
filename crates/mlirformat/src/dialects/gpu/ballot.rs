#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.ballot`: Collects predicate values from all threads in a subgroup.
///
/// The `ballot` op performs a ballot operation across all threads in a subgroup.
/// Each thread contributes its predicate value as a single bit. The result is an
/// integer where the Nth bit is set iff the Nth thread's predicate is true.
///
/// The result type must be a signless integer type. The exact supported widths
/// are target-dependent. Common GPU targets support i32 and i64.
///
/// Example:
/// ```mlir
/// %0 = gpu.ballot %pred : i32
/// %1 = gpu.ballot %pred : i64
/// ```
#[mlir::op(
    "gpu.ballot",
    format = "$predicate attr-dict `:` type($result)",
    results(result),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    ),
    types(
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "result" = Tp::Int(
            None,
            Some(Sign::Signless)
        )
    )
)]
pub struct BallotOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ballot_accept_0 {
            input: r#"module attributes {gpu.container_module} {
  gpu.module @kernels {
    gpu.func @gpu_ballot(%arg0: i1) -> (i32, i64) {
      %0 = gpu.ballot %arg0 : i32
      %1 = gpu.ballot %arg0 : i64
      gpu.return %0, %1 : i32, i64
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.module @kernels {
    gpu.func @gpu_ballot(%arg0: i1) -> (i32, i64) {
      %0 = gpu.ballot %arg0 : i32
      %1 = gpu.ballot %arg0 : i64
      gpu.return %0, %1 : i32, i64
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (i1) -> (i32, i64)}> ({
    ^bb0(%arg0: i1):
      %0 = "gpu.ballot"(%arg0) : (i1) -> i32
      %1 = "gpu.ballot"(%arg0) : (i1) -> i64
      "gpu.return"(%0, %1) : (i32, i64) -> ()
    }) {sym_name = "gpu_ballot"} : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept ballot_accept_1 {
            input: r#"func.func private @side_effect(%arg0 : f32, %arg1 : f32)
func.func private @use_i32(%arg0 : i32)

func.func @broadcast_hoisting(%arg0 : f32, %arg1 : i32, %arg2 : index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  scf.for %i = %c0 to %arg2 step %c1 {
    %0 = gpu.subgroup_broadcast %arg0, first_active_lane : f32
    %1 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : f32
    func.call @side_effect(%0, %1) : (f32, f32) -> ()
  }
  func.return
}

func.func @ballot_no_hoisting(%pred: i1, %n: index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  scf.for %i = %c0 to %n step %c1 {
    %0 = gpu.ballot %pred : i32
    func.call @use_i32(%0) : (i32) -> ()
  }
  func.return
}
"#,
            custom: r#"module {
  func.func private @side_effect(f32, f32)
  func.func private @use_i32(i32)
  func.func @broadcast_hoisting(%arg0: f32, %arg1: i32, %arg2: index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    scf.for %arg3 = %c0 to %arg2 step %c1 {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : f32
      %1 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : f32
      func.call @side_effect(%0, %1) : (f32, f32) -> ()
    }
    return
  }
  func.func @ballot_no_hoisting(%arg0: i1, %arg1: index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    scf.for %arg2 = %c0 to %arg1 step %c1 {
      %0 = gpu.ballot %arg0 : i32
      func.call @use_i32(%0) : (i32) -> ()
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "side_effect", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "use_i32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32, index) -> (), sym_name = "broadcast_hoisting"}> ({
  ^bb0(%arg3: f32, %arg4: i32, %arg5: index):
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%3, %arg5, %4) ({
    ^bb0(%arg6: index):
      %5 = "gpu.subgroup_broadcast"(%arg3) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (f32) -> f32
      %6 = "gpu.subgroup_broadcast"(%arg3, %arg4) <{broadcast_type = #gpu<broadcast specific_lane>}> : (f32, i32) -> f32
      "func.call"(%5, %6) <{callee = @side_effect}> : (f32, f32) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, index) -> (), sym_name = "ballot_no_hoisting"}> ({
  ^bb0(%arg0: i1, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%0, %arg1, %1) ({
    ^bb0(%arg2: index):
      %2 = "gpu.ballot"(%arg0) : (i1) -> i32
      "func.call"(%2) <{callee = @use_i32}> : (i32) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ballot_accept_2 {
            input: r#"gpu.module @test_module {
func.func @broadcast(%arg0 : index, %arg1 : i32) -> (index, index) {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : index
  %1 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : index
  func.return %0, %1 : index, index
}

func.func @broadcast_i8(%arg0 : i8, %arg1 : i32) -> (i8, i8) {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : i8
  %1 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : i8
  func.return %0, %1 : i8, i8
}

func.func @broadcast_4xi16(%arg0 : vector<4xi16>) -> vector<4xi16> {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : vector<4xi16>
  func.return %0 : vector<4xi16>
}

func.func @broadcast_2x2xi16(%arg0 : vector<2x2xi16>) -> vector<2x2xi16> {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : vector<2x2xi16>
  func.return %0 : vector<2x2xi16>
}

func.func @broadcast_memref(%arg0 : memref<?xi32>) -> memref<?xi32> {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : memref<?xi32>
  func.return %0 : memref<?xi32>
}

func.func @broadcast_i48(%arg0 : i48) -> i48 {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : i48
  func.return %0 : i48
}

func.func @broadcast_3xi16(%arg0 : vector<3xi16>) -> vector<3xi16> {
  %0 = gpu.subgroup_broadcast %arg0, first_active_lane : vector<3xi16>
  func.return %0 : vector<3xi16>
}

func.func @ballot(%pred: i1) -> (i32, i64) {
  %0 = gpu.ballot %pred : i32
  %1 = gpu.ballot %pred : i64
  func.return %0, %1 : i32, i64
}
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @broadcast(%arg0: index, %arg1: i32) -> (index, index) {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : index
      %1 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : index
      return %0, %1 : index, index
    }
    func.func @broadcast_i8(%arg0: i8, %arg1: i32) -> (i8, i8) {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : i8
      %1 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : i8
      return %0, %1 : i8, i8
    }
    func.func @broadcast_4xi16(%arg0: vector<4xi16>) -> vector<4xi16> {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : vector<4xi16>
      return %0 : vector<4xi16>
    }
    func.func @broadcast_2x2xi16(%arg0: vector<2x2xi16>) -> vector<2x2xi16> {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : vector<2x2xi16>
      return %0 : vector<2x2xi16>
    }
    func.func @broadcast_memref(%arg0: memref<?xi32>) -> memref<?xi32> {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : memref<?xi32>
      return %0 : memref<?xi32>
    }
    func.func @broadcast_i48(%arg0: i48) -> i48 {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : i48
      return %0 : i48
    }
    func.func @broadcast_3xi16(%arg0: vector<3xi16>) -> vector<3xi16> {
      %0 = gpu.subgroup_broadcast %arg0, first_active_lane : vector<3xi16>
      return %0 : vector<3xi16>
    }
    func.func @ballot(%arg0: i1) -> (i32, i64) {
      %0 = gpu.ballot %arg0 : i32
      %1 = gpu.ballot %arg0 : i64
      return %0, %1 : i32, i64
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (index, i32) -> (index, index), sym_name = "broadcast"}> ({
    ^bb0(%arg8: index, %arg9: i32):
      %9 = "gpu.subgroup_broadcast"(%arg8) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (index) -> index
      %10 = "gpu.subgroup_broadcast"(%arg8, %arg9) <{broadcast_type = #gpu<broadcast specific_lane>}> : (index, i32) -> index
      "func.return"(%9, %10) : (index, index) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (i8, i32) -> (i8, i8), sym_name = "broadcast_i8"}> ({
    ^bb0(%arg6: i8, %arg7: i32):
      %7 = "gpu.subgroup_broadcast"(%arg6) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (i8) -> i8
      %8 = "gpu.subgroup_broadcast"(%arg6, %arg7) <{broadcast_type = #gpu<broadcast specific_lane>}> : (i8, i32) -> i8
      "func.return"(%7, %8) : (i8, i8) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (vector<4xi16>) -> vector<4xi16>, sym_name = "broadcast_4xi16"}> ({
    ^bb0(%arg5: vector<4xi16>):
      %6 = "gpu.subgroup_broadcast"(%arg5) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (vector<4xi16>) -> vector<4xi16>
      "func.return"(%6) : (vector<4xi16>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (vector<2x2xi16>) -> vector<2x2xi16>, sym_name = "broadcast_2x2xi16"}> ({
    ^bb0(%arg4: vector<2x2xi16>):
      %5 = "gpu.subgroup_broadcast"(%arg4) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (vector<2x2xi16>) -> vector<2x2xi16>
      "func.return"(%5) : (vector<2x2xi16>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (memref<?xi32>) -> memref<?xi32>, sym_name = "broadcast_memref"}> ({
    ^bb0(%arg3: memref<?xi32>):
      %4 = "gpu.subgroup_broadcast"(%arg3) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (memref<?xi32>) -> memref<?xi32>
      "func.return"(%4) : (memref<?xi32>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (i48) -> i48, sym_name = "broadcast_i48"}> ({
    ^bb0(%arg2: i48):
      %3 = "gpu.subgroup_broadcast"(%arg2) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (i48) -> i48
      "func.return"(%3) : (i48) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (vector<3xi16>) -> vector<3xi16>, sym_name = "broadcast_3xi16"}> ({
    ^bb0(%arg1: vector<3xi16>):
      %2 = "gpu.subgroup_broadcast"(%arg1) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (vector<3xi16>) -> vector<3xi16>
      "func.return"(%2) : (vector<3xi16>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (i1) -> (i32, i64), sym_name = "ballot"}> ({
    ^bb0(%arg0: i1):
      %0 = "gpu.ballot"(%arg0) : (i1) -> i32
      %1 = "gpu.ballot"(%arg0) : (i1) -> i64
      "func.return"(%0, %1) : (i32, i64) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
