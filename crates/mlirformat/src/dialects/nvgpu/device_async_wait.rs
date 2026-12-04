#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.device_async_wait`: Wait for async gpu ops to complete.
///
/// The `nvgpu.device_async_wait` op will block the execution thread until the group
/// associated with the source token is fully completed.
///
/// The optional `$numGroups` attribute gives an upper bound of the number of
/// groups uncompleted when the wait can unblock the thread. For example,  if
/// 16 async groups are pushe and `$numGroups` is set to 12, then the thread
/// will unblock when 12 groups or fewer are in flight (4 groups have
/// completed).
///
/// Example:
///
/// ```mlir
/// nvgpu.device_async_wait %0
/// ```
#[mlir::op(
    "nvgpu.device_async_wait",
    format = "$asyncDependencies attr-dict",
    ods("numGroups" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types("asyncDependencies" = Tp::Dialect("nvgpu.device.async.token"))
)]
pub struct DeviceAsyncWaitOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: ValueId,
    #[attr(name = "numGroups", int = "i32")]
    pub num_groups: Option<Attribute<'a>>,
    #[dtype(is = "!nvgpu.device.async.token")]
    pub async_dependencies_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept device_async_wait_accept_0 {
            input: r#"func.func @abort_if_subview(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> vector<1x2xf16> {
  %shm = memref.alloc() : memref<128x32xf16, 3>
  %shmView = memref.subview %shm[0, 0][64, 32][1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x32xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shmView[%fragRow, %fragCol] {numTiles = 1 : i32, transpose = false}
      : memref<64x32xf16, 3> -> vector<1x2xf16>

  return %mat: vector<1x2xf16>
}
"#,
            custom: r#"module {
  func.func @abort_if_subview(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> vector<1x2xf16> {
    %alloc = memref.alloc() : memref<128x32xf16, 3>
    %subview = memref.subview %alloc[0, 0] [64, 32] [1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x32xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %subview[%arg5, %arg6] {numTiles = 1 : i32, transpose = false} : memref<64x32xf16, 3> -> vector<1x2xf16>
    return %2 : vector<1x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> vector<1x2xf16>, sym_name = "abort_if_subview"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x32xf16, 3>
    %1 = "memref.subview"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 64, 32>, static_strides = array<i64: 1, 1>}> : (memref<128x32xf16, 3>) -> memref<64x32xf16, 3>
    %2 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x32xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %4 = "nvgpu.ldmatrix"(%1, %arg5, %arg6) <{numTiles = 1 : i32, transpose = false}> : (memref<64x32xf16, 3>, index, index) -> vector<1x2xf16>
    "func.return"(%4) : (vector<1x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept device_async_wait_accept_1 {
            input: r#"func.func @optimize_128x32xf16_32x128xf16(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> (vector<4x2xf16>, vector<4x2xf16>) {
  %shm = memref.alloc() : memref<128x32xf16, 3>
  %shmB = memref.alloc() : memref<32x128xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x32xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shm[%fragRow, %fragCol] {numTiles = 4 : i32, transpose = false}
      : memref<128x32xf16, 3> -> vector<4x2xf16>

  %2 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shmB[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<32x128xf16, 3>
  %3 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %matB = nvgpu.ldmatrix %shmB[%fragRow, %fragCol] {numTiles = 4 : i32, transpose = false}
      : memref<32x128xf16, 3> -> vector<4x2xf16>

  return %mat, %matB: vector<4x2xf16>, vector<4x2xf16>
}
"#,
            custom: r#"module {
  func.func @optimize_128x32xf16_32x128xf16(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> (vector<4x2xf16>, vector<4x2xf16>) {
    %alloc = memref.alloc() : memref<128x32xf16, 3>
    %alloc_0 = memref.alloc() : memref<32x128xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x32xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %alloc[%arg5, %arg6] {numTiles = 4 : i32, transpose = false} : memref<128x32xf16, 3> -> vector<4x2xf16>
    %3 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc_0[%arg3, %arg4], 8 : memref<128x128xf16> to memref<32x128xf16, 3>
    %4 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %5 = nvgpu.ldmatrix %alloc_0[%arg5, %arg6] {numTiles = 4 : i32, transpose = false} : memref<32x128xf16, 3> -> vector<4x2xf16>
    return %2, %5 : vector<4x2xf16>, vector<4x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> (vector<4x2xf16>, vector<4x2xf16>), sym_name = "optimize_128x32xf16_32x128xf16"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x32xf16, 3>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x128xf16, 3>
    %2 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x32xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %4 = "nvgpu.ldmatrix"(%0, %arg5, %arg6) <{numTiles = 4 : i32, transpose = false}> : (memref<128x32xf16, 3>, index, index) -> vector<4x2xf16>
    %5 = "nvgpu.device_async_copy"(%1, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<32x128xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %6 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %7 = "nvgpu.ldmatrix"(%1, %arg5, %arg6) <{numTiles = 4 : i32, transpose = false}> : (memref<32x128xf16, 3>, index, index) -> vector<4x2xf16>
    "func.return"(%4, %7) : (vector<4x2xf16>, vector<4x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept device_async_wait_accept_2 {
            input: r#"func.func @small_column_size_f64(%arg0: memref<32x32xf64>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> f64 {
  %shm = memref.alloc() : memref<32x4xf64, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 2
      : memref<32x32xf64> to memref<32x4xf64, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %el = memref.load %shm[%fragRow, %fragCol] : memref<32x4xf64, 3>

  return %el: f64
}

func.func @too_small_column_size_f16(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> vector<1x2xf16> {
  %shm = memref.alloc() : memref<128x8xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x8xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shm[%fragRow, %fragCol] {numTiles = 1 : i32, transpose = false}
      : memref<128x8xf16, 3> -> vector<1x2xf16>

  return %mat: vector<1x2xf16>
}
"#,
            custom: r#"module {
  func.func @small_column_size_f64(%arg0: memref<32x32xf64>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> f64 {
    %alloc = memref.alloc() : memref<32x4xf64, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 2 : memref<32x32xf64> to memref<32x4xf64, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = memref.load %alloc[%arg5, %arg6] : memref<32x4xf64, 3>
    return %2 : f64
  }
  func.func @too_small_column_size_f16(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> vector<1x2xf16> {
    %alloc = memref.alloc() : memref<128x8xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x8xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %alloc[%arg5, %arg6] {numTiles = 1 : i32, transpose = false} : memref<128x8xf16, 3> -> vector<1x2xf16>
    return %2 : vector<1x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32x32xf64>, index, index, index, index, index, index) -> f64, sym_name = "small_column_size_f64"}> ({
  ^bb0(%arg7: memref<32x32xf64>, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index):
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x4xf64, 3>
    %5 = "nvgpu.device_async_copy"(%4, %arg10, %arg11, %arg7, %arg8, %arg9) <{dstElements = 2 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<32x4xf64, 3>, index, index, memref<32x32xf64>, index, index) -> !nvgpu.device.async.token
    %6 = "nvgpu.device_async_create_group"(%5) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%6) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %7 = "memref.load"(%4, %arg12, %arg13) : (memref<32x4xf64, 3>, index, index) -> f64
    "func.return"(%7) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> vector<1x2xf16>, sym_name = "too_small_column_size_f16"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x8xf16, 3>
    %1 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x8xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %2 = "nvgpu.device_async_create_group"(%1) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%2) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %3 = "nvgpu.ldmatrix"(%0, %arg5, %arg6) <{numTiles = 1 : i32, transpose = false}> : (memref<128x8xf16, 3>, index, index) -> vector<1x2xf16>
    "func.return"(%3) : (vector<1x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept device_async_wait_cover_0 {
            input: r#"!t = !transform.any_op
func.func @async_depth_2_peeled(%global: memref<?xf32>) {
  %c0 = arith.constant 0 : index
  %c98 = arith.constant 98 : index
  %c100 = arith.constant 100 : index
  %c4 = arith.constant 4 : index
  %shared = memref.alloc(%c100) : memref<?xf32, #gpu.address_space<workgroup>>
  %c0f = arith.constant 0.0 : f32
  scf.for %i = %c0 to %c98 step %c4 {
    %c96 = arith.constant 96 : index
    %cond = arith.cmpi slt, %i, %c96 : index
    %c2 = arith.constant 2 : index
    %read_size = arith.select %cond, %c4, %c2 : index
    %token = nvgpu.device_async_copy %global[%i], %shared[%i], 4, %read_size
      : memref<?xf32> to memref<?xf32, #gpu.address_space<workgroup>>
    nvgpu.device_async_wait %token
  }
  return
}
"#,
            custom: r#"module {
  func.func @async_depth_2_peeled(%arg0: memref<?xf32>) {
    %c0 = arith.constant 0 : index
    %c98 = arith.constant 98 : index
    %c100 = arith.constant 100 : index
    %c4 = arith.constant 4 : index
    %alloc = memref.alloc(%c100) : memref<?xf32, #gpu.address_space<workgroup>>
    %cst = arith.constant 0.000000e+00 : f32
    scf.for %arg1 = %c0 to %c98 step %c4 {
      %c96 = arith.constant 96 : index
      %0 = arith.cmpi slt, %arg1, %c96 : index
      %c2 = arith.constant 2 : index
      %1 = arith.select %0, %c4, %c2 : index
      %2 = nvgpu.device_async_copy %arg0[%arg1], %alloc[%arg1], 4, %1 : memref<?xf32> to memref<?xf32, #gpu.address_space<workgroup>>
      nvgpu.device_async_wait %2
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> (), sym_name = "async_depth_2_peeled"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 98 : index}> : () -> index
    %2 = "arith.constant"() <{value = 100 : index}> : () -> index
    %3 = "arith.constant"() <{value = 4 : index}> : () -> index
    %4 = "memref.alloc"(%2) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
    %5 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "scf.for"(%0, %1, %3) ({
    ^bb0(%arg1: index):
      %6 = "arith.constant"() <{value = 96 : index}> : () -> index
      %7 = "arith.cmpi"(%arg1, %6) <{predicate = 2 : i64}> : (index, index) -> i1
      %8 = "arith.constant"() <{value = 2 : index}> : () -> index
      %9 = "arith.select"(%7, %3, %8) : (i1, index, index) -> index
      %10 = "nvgpu.device_async_copy"(%4, %arg1, %arg0, %arg1, %9) <{dstElements = 4 : index, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (memref<?xf32, #gpu.address_space<workgroup>>, index, memref<?xf32>, index, index) -> !nvgpu.device.async.token
      "nvgpu.device_async_wait"(%10) : (!nvgpu.device.async.token) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
