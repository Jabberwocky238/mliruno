module {
  func.func @multiple_launches() {
    %c8 = arith.constant 8 : index
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c8, %arg7 = %c8, %arg8 = %c8) threads(%arg3, %arg4, %arg5) in (%arg9 = %c8, %arg10 = %c8, %arg11 = %c8) {
      gpu.terminator
    }
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c8, %arg7 = %c8, %arg8 = %c8) threads(%arg3, %arg4, %arg5) in (%arg9 = %c8, %arg10 = %c8, %arg11 = %c8) {
      gpu.terminator
    }
    %0 = gpu.wait async
    %1 = gpu.launch async [%0] blocks(%arg0, %arg1, %arg2) in (%arg6 = %c8, %arg7 = %c8, %arg8 = %c8) threads(%arg3, %arg4, %arg5) in (%arg9 = %c8, %arg10 = %c8, %arg11 = %c8) {
      gpu.terminator
    }
    %2 = gpu.launch async blocks(%arg0, %arg1, %arg2) in (%arg6 = %c8, %arg7 = %c8, %arg8 = %c8) threads(%arg3, %arg4, %arg5) in (%arg9 = %c8, %arg10 = %c8, %arg11 = %c8) {
      gpu.terminator
    }
    return
  }
}

// -----
module {
  llvm.mlir.global internal @global(42 : i64) {addr_space = 0 : i32} : i64
  func.func @function_call(%arg0: memref<?xf32>) {
    %c8 = arith.constant 8 : index
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c8, %arg8 = %c8, %arg9 = %c8) threads(%arg4, %arg5, %arg6) in (%arg10 = %c8, %arg11 = %c8, %arg12 = %c8) {
      func.call @device_function() : () -> ()
      func.call @device_function() : () -> ()
      %0 = llvm.mlir.addressof @global : !llvm.ptr
      gpu.terminator
    }
    return
  }
  func.func @device_function() {
    call @recursive_device_function() : () -> ()
    return
  }
  func.func @recursive_device_function() {
    call @recursive_device_function() : () -> ()
    return
  }
}

// -----
module {
  func.func @non_constant_launches(%arg0: index) {
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %arg0, %arg8 = %arg0, %arg9 = %arg0) threads(%arg4, %arg5, %arg6) in (%arg10 = %arg0, %arg11 = %arg0, %arg12 = %arg0) {
      gpu.terminator
    }
    return
  }
}

// -----
module {
  func.func @launch_memory_attributions_1(%arg0: memref<*xf32>) {
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %dim = memref.dim %arg0, %c2 : memref<*xf32>
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c1, %arg8 = %c1, %arg9 = %c1) threads(%arg4, %arg5, %arg6) in (%arg10 = %c1, %arg11 = %c1, %arg12 = %c1) private(%arg13 : memref<3xf32, 5>) {
      %0 = memref.load %arg13[%c2] : memref<3xf32, 5>
      gpu.terminator
    }
    return
  }
}

// -----
module {
  func.func @launch_cooperative() {
    %c8 = arith.constant 8 : index
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c8, %arg7 = %c8, %arg8 = %c8) threads(%arg3, %arg4, %arg5) in (%arg9 = %c8, %arg10 = %c8, %arg11 = %c8) cooperative {
      gpu.terminator
    }
    return
  }
}

