#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Target the `gpu.launch op` and rewrite all `scf.forall` nested in it to
/// distributed `gpu.thread_id` attribute.
///
/// The operation searches for `scf.forall` ops nested under `target` and maps
/// each such op to GPU threads.
///
/// `scf.forall` induction variables are rewritten to `gpu.thread_id` according
/// to the `mapping` attribute.
///
/// Different types of mappings attributes are supported:
///   - the block_dims is a list of integers that specifies the number of
///     threads in each dimension. This is a mandatory attribute that is used
///     to constrain the number of threads in each dimension. If an
///     `scf.forall` op is mapped to fewer threads, predication occurs.
///   - the warp_dims is a list of integers that specifies the number of
///     warps in each dimension. This is an optional attribute that is used
///     to constrain the number of warps in each dimension. When present, this
///     attribute must be specified in a way that is compatible with the
///     block_dims attribute. If an `scf.forall` op is mapped to fewer warps,
///     predication occurs.
///
/// Dynamic `scf.forall` trip counts are currently not supported.
/// Dynamic block dim sizes are currently not supported.
///
/// Only **bufferized** `scf.forall` are currently supported.
/// Only `scf.forall` distributed to **at most 3 dimensions** are
/// currently supported.
///
/// The `sync_after_distribute`attribute controls whether a `gpu.barrier` is
/// inserted after each scf.forall op. At this time, this is an all or nothing
/// choice. This will need to be tightened in the future.
///
/// The operation alters the block size of the given gpu_launch using the
/// mandatory block_dims argument.
///
/// #### Return modes:
///
/// This operation ignores non-`gpu_launch` ops and drops them in the return.
///
/// If any scf.forall with tensors is found, the transform definitely
/// fails.
///
/// If all the `scf.forall` operations with gpu.thread mapping contained
/// within the `LaunchOp` referred to by the `target` handle lower to GPU
/// properly, the transform succeeds. Otherwise the transform definitely
/// fails.
///
/// scf.forall operations with mappings other than gpu.thread are
/// ignored.
///
/// The returned handle points to the same LaunchOp operand, consuming it and
/// producing a new SSA value to satisfy chaining and linearity of the IR
/// properties.
///
/// #### Example:
///
/// ```text
/// gpu.launch blocks(%bx, %by, %bz) in (%x = %0, %y = %1, %z = %2)
///            threads(%tx, %ty, %tz) in (%tx = %3, %ty = %4, %tz = %5) {
///   scf.forall (%i, %j) in (7, 9) {
///     ... // body 1
///   } {mapping = [#gpu.thread<x>, #gpu.thread<y>, #gpu.thread<z>]}
///   scf.forall (%i) in (12) {
///     ... // body 2
///   } {mapping = [#gpu.thread<x>]}
///   gpu.terminator
/// }
/// ```
///
/// is translated to:
///
/// ```text
/// %bdimX = arith.constant 12 : index
/// %bdimY = arith.constant 9 : index
/// gpu.launch blocks(%bx, %by, %bz) in (%x = %0, %y = %1, %z = %2)
///        threads(%tx, %ty, %tz) in (%tx = %bdimX, %ty = %bdimY, %tz = %5) {
///   if (threadIdx.x < 9 && threadIdx.y < 7) {
///     ... // body 1
///   }
///   gpu.barrier
///   if (threadIdx.y < 1) {
///     ... // body 2
///   }
///   gpu.barrier
///   gpu.terminator
/// }
/// ```
#[mlir::op(
    "transform.gpu.map_nested_forall_to_threads",
    format = "$target `block_dims` `=` $block_dims (`sync_after_distribute` `=` $sync_after_distribute^)? (`warp_size` `=` $warp_size^)? attr-dict `:` functional-type($target, $result)",
    results(result)
)]
pub struct MapNestedForallToThreads<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64", default = "{}")]
    pub block_dims: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub sync_after_distribute: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "32")]
    pub warp_size: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gpu_map_nested_forall_to_threads_accept_0 {
            input: r#"!type = memref<32x32xf32>
func.func @saxpy2d_singleloop(%x: !type, %y: !type, %stream : !gpu.async.token) -> !type {
  %c32 = arith.constant 32 : index
  %one = arith.constant 1 : index
  %name = gpu.launch async[%stream] blocks(%arg3, %arg4, %arg5) in (%arg9 = %one, %arg10 = %one, %arg11 = %one)
            threads(%arg6, %arg7, %arg8) in (%arg12 = %one, %arg13 = %one, %arg14 = %one)
  {
    scf.forall (%i) in (%c32) {
        %4 = memref.load %x[%i, %i] : !type
        %5 = memref.load %y[%i, %i] : !type
        %6 = arith.mulf %4, %5 : f32
        memref.store %6, %y[%i, %i] : !type
     }  { mapping = [#gpu.thread<x>] }
    gpu.terminator
  }
  return %y : !type
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %funcop = transform.structured.match ops{["gpu.launch"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.gpu.map_nested_forall_to_threads %funcop block_dims = [32, 1, 1] : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @saxpy2d_singleloop(%arg0: memref<32x32xf32>, %arg1: memref<32x32xf32>, %arg2: !gpu.async.token) -> memref<32x32xf32> {
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    %0 = gpu.launch async [%arg2] blocks(%arg3, %arg4, %arg5) in (%arg9 = %c1, %arg10 = %c1, %arg11 = %c1) threads(%arg6, %arg7, %arg8) in (%arg12 = %c1, %arg13 = %c1, %arg14 = %c1) {
      scf.forall (%arg15) in (%c32) {
        %1 = memref.load %arg0[%arg15, %arg15] : memref<32x32xf32>
        %2 = memref.load %arg1[%arg15, %arg15] : memref<32x32xf32>
        %3 = arith.mulf %1, %2 : f32
        memref.store %3, %arg1[%arg15, %arg15] : memref<32x32xf32>
      } {mapping = [#gpu.thread<x>]}
      gpu.terminator
    }
    return %arg1 : memref<32x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["gpu.launch"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.gpu.map_nested_forall_to_threads %0 block_dims = [32, 1, 1] : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32x32xf32>, memref<32x32xf32>, !gpu.async.token) -> memref<32x32xf32>, sym_name = "saxpy2d_singleloop"}> ({
  ^bb0(%arg1: memref<32x32xf32>, %arg2: memref<32x32xf32>, %arg3: !gpu.async.token):
    %2 = "arith.constant"() <{value = 32 : index}> : () -> index
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "gpu.launch"(%arg3, %3, %3, %3, %3, %3, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index):
      "scf.forall"(%2) <{mapping = [#gpu.thread<x>], operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
      ^bb0(%arg16: index):
        %5 = "memref.load"(%arg1, %arg16, %arg16) : (memref<32x32xf32>, index, index) -> f32
        %6 = "memref.load"(%arg2, %arg16, %arg16) : (memref<32x32xf32>, index, index) -> f32
        %7 = "arith.mulf"(%5, %6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "memref.store"(%7, %arg2, %arg16, %arg16) : (f32, memref<32x32xf32>, index, index) -> ()
        "scf.forall.in_parallel"() ({
        ^bb0:
        }) : () -> ()
      }) : (index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (!gpu.async.token, index, index, index, index, index, index) -> !gpu.async.token
    "func.return"(%arg2) : (memref<32x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["gpu.launch"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.gpu.map_nested_forall_to_threads"(%0) <{block_dims = array<i64: 32, 1, 1>, sync_after_distribute = true, warp_size = 32 : i64}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_map_nested_forall_to_threads_accept_1 {
            input: r#"!type4d = memref<32x64x4x32xf32>

func.func @saxpy4d(%x: !type4d, %y: !type4d, %alpha : f32) -> !type4d {
  %c32 = arith.constant 32 : index
  %c64 = arith.constant 64 : index
  %c4 = arith.constant 4 : index
  scf.forall (%i, %j) in (%c32, %c64) {
    scf.forall (%k, %l) in (%c4, %c32) {
      %4 = memref.load %x[%i, %j, %k, %l] : !type4d
      %5 = memref.load %y[%i, %j, %k, %l] : !type4d
      %6 = math.fma %alpha, %4, %5 : f32
      memref.store %6, %y[%i, %j, %k, %l] : !type4d
    }  { mapping = [#gpu.thread<y>, #gpu.thread<x>] }
  }  { mapping = [#gpu.block<x>, #gpu.block<y>] }
  return %y : !type4d
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %funcop = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %gpuLaunch = transform.gpu.map_forall_to_blocks %funcop { generate_gpu_launch } : (!transform.any_op) -> !transform.any_op
    transform.gpu.map_nested_forall_to_threads %gpuLaunch block_dims = [32, 4, 1] : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @saxpy4d(%arg0: memref<32x64x4x32xf32>, %arg1: memref<32x64x4x32xf32>, %arg2: f32) -> memref<32x64x4x32xf32> {
    %c32 = arith.constant 32 : index
    %c64 = arith.constant 64 : index
    %c4 = arith.constant 4 : index
    scf.forall (%arg3, %arg4) in (%c32, %c64) {
      scf.forall (%arg5, %arg6) in (%c4, %c32) {
        %0 = memref.load %arg0[%arg3, %arg4, %arg5, %arg6] : memref<32x64x4x32xf32>
        %1 = memref.load %arg1[%arg3, %arg4, %arg5, %arg6] : memref<32x64x4x32xf32>
        %2 = math.fma %arg2, %0, %1 : f32
        memref.store %2, %arg1[%arg3, %arg4, %arg5, %arg6] : memref<32x64x4x32xf32>
      } {mapping = [#gpu.thread<y>, #gpu.thread<x>]}
    } {mapping = [#gpu.block<x>, #gpu.block<y>]}
    return %arg1 : memref<32x64x4x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.gpu.map_forall_to_blocks %0 generate_gpu_launch : (!transform.any_op) -> !transform.any_op
      %2 = transform.gpu.map_nested_forall_to_threads %1 block_dims = [32, 4, 1] : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32x64x4x32xf32>, memref<32x64x4x32xf32>, f32) -> memref<32x64x4x32xf32>, sym_name = "saxpy4d"}> ({
  ^bb0(%arg1: memref<32x64x4x32xf32>, %arg2: memref<32x64x4x32xf32>, %arg3: f32):
    %3 = "arith.constant"() <{value = 32 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    %5 = "arith.constant"() <{value = 4 : index}> : () -> index
    "scf.forall"(%3, %4) <{mapping = [#gpu.block<x>, #gpu.block<y>], operandSegmentSizes = array<i32: 0, 2, 0, 0>, staticLowerBound = array<i64: 0, 0>, staticStep = array<i64: 1, 1>, staticUpperBound = array<i64: -9223372036854775808, -9223372036854775808>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "scf.forall"(%5, %3) <{mapping = [#gpu.thread<y>, #gpu.thread<x>], operandSegmentSizes = array<i32: 0, 2, 0, 0>, staticLowerBound = array<i64: 0, 0>, staticStep = array<i64: 1, 1>, staticUpperBound = array<i64: -9223372036854775808, -9223372036854775808>}> ({
      ^bb0(%arg6: index, %arg7: index):
        %6 = "memref.load"(%arg1, %arg4, %arg5, %arg6, %arg7) : (memref<32x64x4x32xf32>, index, index, index, index) -> f32
        %7 = "memref.load"(%arg2, %arg4, %arg5, %arg6, %arg7) : (memref<32x64x4x32xf32>, index, index, index, index) -> f32
        %8 = "math.fma"(%arg3, %6, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32, f32) -> f32
        "memref.store"(%8, %arg2, %arg4, %arg5, %arg6, %arg7) : (f32, memref<32x64x4x32xf32>, index, index, index, index) -> ()
        "scf.forall.in_parallel"() ({
        ^bb0:
        }) : () -> ()
      }) : (index, index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index, index) -> ()
    "func.return"(%arg2) : (memref<32x64x4x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.gpu.map_forall_to_blocks"(%0) <{generate_gpu_launch}> : (!transform.any_op) -> !transform.any_op
      %2 = "transform.gpu.map_nested_forall_to_threads"(%1) <{block_dims = array<i64: 32, 4, 1>, sync_after_distribute = true, warp_size = 32 : i64}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_map_nested_forall_to_threads_accept_2 {
            input: r#"!type = memref<2 x 32 x f32>
!type1d = memref<32 x f32>


func.func @warpgroup_3d(%x: !type, %y: !type, %t: !type1d, %alpha : f32, %stream : !gpu.async.token) -> !type {
  %c1 = arith.constant 1 : index
  %c3 = arith.constant 3 : index
  %one = arith.constant 1 : index

  %name = gpu.launch async[%stream] blocks(%arg3, %arg4, %arg5) in (%arg9 = %one, %arg10 = %one, %arg11 = %one)
            threads(%arg6, %arg7, %arg8) in (%arg12 = %one, %arg13 = %one, %arg14 = %one)
  {
    scf.forall (%i, %j) in (%c3, %c1) {
        %4 = memref.load %x[%i, %j] : !type
        %5 = memref.load %y[%i, %j] : !type
        %6 = math.fma %alpha, %4, %5 : f32
        memref.store %6, %y[%i, %j] : !type
     }  { mapping = [#gpu.warpgroup<x>, #gpu.warpgroup<y>]}
    gpu.terminator
  }
  return %y : !type
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %funcop = transform.structured.match ops{["gpu.launch"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.gpu.map_nested_forall_to_threads %funcop block_dims = [512, 2, 1] : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @warpgroup_3d(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token) -> memref<2x32xf32> {
    %c1 = arith.constant 1 : index
    %c3 = arith.constant 3 : index
    %c1_0 = arith.constant 1 : index
    %0 = gpu.launch async [%arg4] blocks(%arg5, %arg6, %arg7) in (%arg11 = %c1_0, %arg12 = %c1_0, %arg13 = %c1_0) threads(%arg8, %arg9, %arg10) in (%arg14 = %c1_0, %arg15 = %c1_0, %arg16 = %c1_0) {
      scf.forall (%arg17, %arg18) in (%c3, %c1) {
        %1 = memref.load %arg0[%arg17, %arg18] : memref<2x32xf32>
        %2 = memref.load %arg1[%arg17, %arg18] : memref<2x32xf32>
        %3 = math.fma %arg3, %1, %2 : f32
        memref.store %3, %arg1[%arg17, %arg18] : memref<2x32xf32>
      } {mapping = [#gpu.warpgroup<x>, #gpu.warpgroup<y>]}
      gpu.terminator
    }
    return %arg1 : memref<2x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["gpu.launch"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.gpu.map_nested_forall_to_threads %0 block_dims = [512, 2, 1] : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x32xf32>, memref<2x32xf32>, memref<32xf32>, f32, !gpu.async.token) -> memref<2x32xf32>, sym_name = "warpgroup_3d"}> ({
  ^bb0(%arg1: memref<2x32xf32>, %arg2: memref<2x32xf32>, %arg3: memref<32xf32>, %arg4: f32, %arg5: !gpu.async.token):
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 3 : index}> : () -> index
    %4 = "arith.constant"() <{value = 1 : index}> : () -> index
    %5 = "gpu.launch"(%arg5, %4, %4, %4, %4, %4, %4) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index, %arg17: index):
      "scf.forall"(%3, %2) <{mapping = [#gpu.warpgroup<x>, #gpu.warpgroup<y>], operandSegmentSizes = array<i32: 0, 2, 0, 0>, staticLowerBound = array<i64: 0, 0>, staticStep = array<i64: 1, 1>, staticUpperBound = array<i64: -9223372036854775808, -9223372036854775808>}> ({
      ^bb0(%arg18: index, %arg19: index):
        %6 = "memref.load"(%arg1, %arg18, %arg19) : (memref<2x32xf32>, index, index) -> f32
        %7 = "memref.load"(%arg2, %arg18, %arg19) : (memref<2x32xf32>, index, index) -> f32
        %8 = "math.fma"(%arg4, %6, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32, f32) -> f32
        "memref.store"(%8, %arg2, %arg18, %arg19) : (f32, memref<2x32xf32>, index, index) -> ()
        "scf.forall.in_parallel"() ({
        ^bb0:
        }) : () -> ()
      }) : (index, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (!gpu.async.token, index, index, index, index, index, index) -> !gpu.async.token
    "func.return"(%arg2) : (memref<2x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["gpu.launch"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.gpu.map_nested_forall_to_threads"(%0) <{block_dims = array<i64: 512, 2, 1>, sync_after_distribute = true, warp_size = 32 : i64}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
