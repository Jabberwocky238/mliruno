#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.host_register`: Registers a memref for access from device.
///
/// This op maps the provided host buffer into the device address space.
///
/// This operation may not be supported in every environment, there is not yet a
/// way to check at runtime whether this feature is supported.
///
/// Writes from the host are guaranteed to be visible to device kernels that are
/// launched afterwards. Writes from the device are guaranteed to be visible on
/// the host after synchronizing with the device kernel completion.
#[mlir::op(
    "gpu.host_register",
    format = "$value attr-dict `:` type($value)",
    types("value" = Tp::And(&[
        Tp::UnrankedMemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct HostRegisterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept host_register_accept_0 {
            input: r#"func.func @main() {
  %arg = memref.alloc() : memref<35xf32>
  %dst = memref.cast %arg : memref<35xf32> to memref<?xf32>
  %one = arith.constant 1 : index
  %c0 = arith.constant 0 : index
  %sx = memref.dim %dst, %c0 : memref<?xf32>
  %cast_dst = memref.cast %dst : memref<?xf32> to memref<*xf32>
  gpu.host_register %cast_dst : memref<*xf32>
  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %one, %grid_y = %one, %grid_z = %one)
             threads(%tx, %ty, %tz) in (%block_x = %sx, %block_y = %one, %block_z = %one) {
    %val = arith.index_cast %tx : index to i32
    %xor = gpu.all_reduce %val uniform {
    ^bb(%lhs : i32, %rhs : i32):
      %xor = arith.xori %lhs, %rhs : i32
      "gpu.yield"(%xor) : (i32) -> ()
    } : (i32) -> (i32)
    %res = arith.sitofp %xor : i32 to f32
    memref.store %res, %dst[%tx] : memref<?xf32>
    gpu.terminator
  }
  call @printMemrefF32(%cast_dst) : (memref<*xf32>) -> ()
  return
}

func.func private @printMemrefF32(memref<*xf32>)
"#,
            custom: r#"module {
  func.func @main() {
    %alloc = memref.alloc() : memref<35xf32>
    %cast = memref.cast %alloc : memref<35xf32> to memref<?xf32>
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %dim = memref.dim %cast, %c0 : memref<?xf32>
    %cast_0 = memref.cast %cast : memref<?xf32> to memref<*xf32>
    gpu.host_register %cast_0 : memref<*xf32>
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %dim, %arg10 = %c1, %arg11 = %c1) {
      %0 = arith.index_cast %arg3 : index to i32
      %1 = gpu.all_reduce  %0 uniform {
      ^bb0(%arg12: i32, %arg13: i32):
        %3 = arith.xori %arg12, %arg13 : i32
        gpu.yield %3 : i32
      } : (i32) -> i32
      %2 = arith.sitofp %1 : i32 to f32
      memref.store %2, %cast[%arg3] : memref<?xf32>
      gpu.terminator
    }
    call @printMemrefF32(%cast_0) : (memref<*xf32>) -> ()
    return
  }
  func.func private @printMemrefF32(memref<*xf32>)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<35xf32>
    %1 = "memref.cast"(%0) : (memref<35xf32>) -> memref<?xf32>
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "memref.dim"(%1, %3) : (memref<?xf32>, index) -> index
    %5 = "memref.cast"(%1) : (memref<?xf32>) -> memref<*xf32>
    "gpu.host_register"(%5) : (memref<*xf32>) -> ()
    "gpu.launch"(%2, %2, %2, %4, %2, %2) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %6 = "arith.index_cast"(%arg3) : (index) -> i32
      %7 = "gpu.all_reduce"(%6) <{uniform}> ({
      ^bb0(%arg12: i32, %arg13: i32):
        %9 = "arith.xori"(%arg12, %arg13) : (i32, i32) -> i32
        "gpu.yield"(%9) : (i32) -> ()
      }) : (i32) -> i32
      %8 = "arith.sitofp"(%7) : (i32) -> f32
      "memref.store"(%8, %1, %arg3) : (f32, memref<?xf32>, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.call"(%5) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept host_register_accept_1 {
            input: r#"func.func @main() {
  %arg = memref.alloc() : memref<13xi32>
  %dst = memref.cast %arg : memref<13xi32> to memref<?xi32>
  %one = arith.constant 1 : index
  %c0 = arith.constant 0 : index
  %sx = memref.dim %dst, %c0 : memref<?xi32>
  %cast_dst = memref.cast %dst : memref<?xi32> to memref<*xi32>
  gpu.host_register %cast_dst : memref<*xi32>
  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %one, %grid_y = %one, %grid_z = %one)
             threads(%tx, %ty, %tz) in (%block_x = %sx, %block_y = %one, %block_z = %one) {
    %t0 = arith.index_cast %tx : index to i32
    memref.store %t0, %dst[%tx] : memref<?xi32>
    gpu.terminator
  }
  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %one, %grid_y = %one, %grid_z = %one)
             threads(%tx, %ty, %tz) in (%block_x = %sx, %block_y = %one, %block_z = %one) {
    %t0 = arith.index_cast %tx : index to i32
    memref.store %t0, %dst[%tx] : memref<?xi32>
    gpu.terminator
  }
  call @printMemrefI32(%cast_dst) : (memref<*xi32>) -> ()
  return
}

func.func private @printMemrefI32(%memref : memref<*xi32>)
"#,
            custom: r#"module {
  func.func @main() {
    %alloc = memref.alloc() : memref<13xi32>
    %cast = memref.cast %alloc : memref<13xi32> to memref<?xi32>
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %dim = memref.dim %cast, %c0 : memref<?xi32>
    %cast_0 = memref.cast %cast : memref<?xi32> to memref<*xi32>
    gpu.host_register %cast_0 : memref<*xi32>
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %dim, %arg10 = %c1, %arg11 = %c1) {
      %0 = arith.index_cast %arg3 : index to i32
      memref.store %0, %cast[%arg3] : memref<?xi32>
      gpu.terminator
    }
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %dim, %arg10 = %c1, %arg11 = %c1) {
      %0 = arith.index_cast %arg3 : index to i32
      memref.store %0, %cast[%arg3] : memref<?xi32>
      gpu.terminator
    }
    call @printMemrefI32(%cast_0) : (memref<*xi32>) -> ()
    return
  }
  func.func private @printMemrefI32(memref<*xi32>)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<13xi32>
    %1 = "memref.cast"(%0) : (memref<13xi32>) -> memref<?xi32>
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "memref.dim"(%1, %3) : (memref<?xi32>, index) -> index
    %5 = "memref.cast"(%1) : (memref<?xi32>) -> memref<*xi32>
    "gpu.host_register"(%5) : (memref<*xi32>) -> ()
    "gpu.launch"(%2, %2, %2, %4, %2, %2) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index, %arg17: index, %arg18: index, %arg19: index, %arg20: index, %arg21: index, %arg22: index, %arg23: index):
      %7 = "arith.index_cast"(%arg15) : (index) -> i32
      "memref.store"(%7, %1, %arg15) : (i32, memref<?xi32>, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "gpu.launch"(%2, %2, %2, %4, %2, %2) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %6 = "arith.index_cast"(%arg3) : (index) -> i32
      "memref.store"(%6, %1, %arg3) : (i32, memref<?xi32>, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.call"(%5) <{callee = @printMemrefI32}> : (memref<*xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xi32>) -> (), sym_name = "printMemrefI32", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept host_register_accept_2 {
            input: r#"func.func @main() {
  %arg = memref.alloc() : memref<13xf32>
  %dst = memref.cast %arg : memref<13xf32> to memref<?xf32>
  %one = arith.constant 1 : index
  %c0 = arith.constant 0 : index
  %sx = memref.dim %dst, %c0 : memref<?xf32>
  %cast_dst = memref.cast %dst : memref<?xf32> to memref<*xf32>
  gpu.host_register %cast_dst : memref<*xf32>
  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %one, %grid_y = %one, %grid_z = %one)
             threads(%tx, %ty, %tz) in (%block_x = %sx, %block_y = %one, %block_z = %one) {
    %t0 = arith.index_cast %tx : index to i32
    %val = arith.sitofp %t0 : i32 to f32
    %width = arith.index_cast %block_x : index to i32
    %offset = arith.constant 4 : i32
    %shfl, %valid = gpu.shuffle xor %val, %offset, %width : f32
    cf.cond_br %valid, ^bb1(%shfl : f32), ^bb0
  ^bb0:
    %m1 = arith.constant -1.0 : f32
    cf.br ^bb1(%m1 : f32)
  ^bb1(%value : f32):
    memref.store %value, %dst[%tx] : memref<?xf32>
    gpu.terminator
  }
  call @printMemrefF32(%cast_dst) : (memref<*xf32>) -> ()
  return
}

func.func private @printMemrefF32(%ptr : memref<*xf32>)
"#,
            custom: r#"module {
  func.func @main() {
    %alloc = memref.alloc() : memref<13xf32>
    %cast = memref.cast %alloc : memref<13xf32> to memref<?xf32>
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %dim = memref.dim %cast, %c0 : memref<?xf32>
    %cast_0 = memref.cast %cast : memref<?xf32> to memref<*xf32>
    gpu.host_register %cast_0 : memref<*xf32>
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %dim, %arg10 = %c1, %arg11 = %c1) {
      %0 = arith.index_cast %arg3 : index to i32
      %1 = arith.sitofp %0 : i32 to f32
      %2 = arith.index_cast %arg9 : index to i32
      %c4_i32 = arith.constant 4 : i32
      %shuffleResult, %valid = gpu.shuffle xor %1, %c4_i32, %2 : f32
      cf.cond_br %valid, ^bb2(%shuffleResult : f32), ^bb1
    ^bb1:  // pred: ^bb0
      %cst = arith.constant -1.000000e+00 : f32
      cf.br ^bb2(%cst : f32)
    ^bb2(%3: f32):  // 2 preds: ^bb0, ^bb1
      memref.store %3, %cast[%arg3] : memref<?xf32>
      gpu.terminator
    }
    call @printMemrefF32(%cast_0) : (memref<*xf32>) -> ()
    return
  }
  func.func private @printMemrefF32(memref<*xf32>)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<13xf32>
    %1 = "memref.cast"(%0) : (memref<13xf32>) -> memref<?xf32>
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "memref.dim"(%1, %3) : (memref<?xf32>, index) -> index
    %5 = "memref.cast"(%1) : (memref<?xf32>) -> memref<*xf32>
    "gpu.host_register"(%5) : (memref<*xf32>) -> ()
    "gpu.launch"(%2, %2, %2, %4, %2, %2) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %6 = "arith.index_cast"(%arg3) : (index) -> i32
      %7 = "arith.sitofp"(%6) : (i32) -> f32
      %8 = "arith.index_cast"(%arg9) : (index) -> i32
      %9 = "arith.constant"() <{value = 4 : i32}> : () -> i32
      %10:2 = "gpu.shuffle"(%7, %9, %8) <{mode = #gpu<shuffle_mode xor>}> : (f32, i32, i32) -> (f32, i1)
      "cf.cond_br"(%10#1, %10#0)[^bb2, ^bb1] <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (i1, f32) -> ()
    ^bb1:  // pred: ^bb0
      %11 = "arith.constant"() <{value = -1.000000e+00 : f32}> : () -> f32
      "cf.br"(%11)[^bb2] : (f32) -> ()
    ^bb2(%12: f32):  // 2 preds: ^bb0, ^bb1
      "memref.store"(%12, %1, %arg3) : (f32, memref<?xf32>, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.call"(%5) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
