module {
  func.func @nested_region_control_flow_div(%arg0: index, %arg1: index) -> memref<?x?xf32> {
    %0 = arith.cmpi eq, %arg0, %arg1 : index
    %alloc = memref.alloc(%arg0, %arg0) : memref<?x?xf32>
    %1 = scf.if %0 -> (memref<?x?xf32>) {
      scf.yield %alloc : memref<?x?xf32>
    } else {
      %alloc_0 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
      scf.yield %alloc_0 : memref<?x?xf32>
    }
    return %1 : memref<?x?xf32>
  }
}

// -----
module {
  func.func @nestedRegionControlFlowAlloca(%arg0: index, %arg1: index, %arg2: f32) -> memref<?x?xf32> {
    %0 = arith.cmpi eq, %arg0, %arg1 : index
    %alloc = memref.alloc(%arg0, %arg0) : memref<?x?xf32>
    %1 = scf.if %0 -> (memref<?x?xf32>) {
      scf.yield %alloc : memref<?x?xf32>
    } else {
      %alloca = memref.alloca(%arg0, %arg1) : memref<?x?xf32>
      %c0 = arith.constant 0 : index
      memref.store %arg2, %alloca[%c0, %c0] : memref<?x?xf32>
      scf.yield %alloc : memref<?x?xf32>
    }
    return %1 : memref<?x?xf32>
  }
}

// -----
module {
  func.func @loop_nested_if_alloc(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<2xf32>) -> memref<2xf32> {
    %alloc = memref.alloc() : memref<2xf32>
    %0 = scf.for %arg4 = %arg0 to %arg1 step %arg2 iter_args(%arg5 = %arg3) -> (memref<2xf32>) {
      %1 = arith.cmpi eq, %arg4, %arg1 : index
      %2 = scf.if %1 -> (memref<2xf32>) {
        %alloc_0 = memref.alloc() : memref<2xf32>
        scf.yield %alloc_0 : memref<2xf32>
      } else {
        scf.yield %alloc : memref<2xf32>
      }
      scf.yield %2 : memref<2xf32>
    }
    return %0 : memref<2xf32>
  }
}

// -----
module {
  func.func @affine_loop() -> f32 {
    %alloc = memref.alloc() : memref<1024xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %0 = affine.for %arg0 = 0 to 10 step 2 iter_args(%arg1 = %cst) -> (f32) {
      %1 = affine.load %alloc[%arg0] : memref<1024xf32>
      %2 = arith.addf %arg1, %1 : f32
      affine.yield %2 : f32
    }
    return %0 : f32
  }
}

// -----
#set = affine_set<() : (0 >= 0)>
module {
  func.func @test_affine_if_1(%arg0: memref<10xf32>) -> memref<10xf32> {
    %0 = affine.if #set() -> memref<10xf32> {
      %alloc = memref.alloc() : memref<10xf32>
      affine.yield %alloc : memref<10xf32>
    } else {
      affine.yield %arg0 : memref<10xf32>
    }
    return %0 : memref<10xf32>
  }
}

// -----
#set = affine_set<() : (0 >= 0)>
module {
  func.func @test_affine_if_2() -> memref<10xf32> {
    %alloc = memref.alloc() : memref<10xf32>
    %0 = affine.if #set() -> memref<10xf32> {
      affine.yield %alloc : memref<10xf32>
    } else {
      %alloc_0 = memref.alloc() : memref<10xf32>
      affine.yield %alloc_0 : memref<10xf32>
    }
    return %0 : memref<10xf32>
  }
}

// -----
#set = affine_set<() : (0 >= 0)>
module {
  func.func @test_affine_if_3() -> memref<10xf32> {
    %alloc = memref.alloc() : memref<10xf32>
    %0 = affine.if #set() -> memref<10xf32> {
      %alloc_0 = memref.alloc() : memref<10xf32>
      affine.yield %alloc_0 : memref<10xf32>
    } else {
      affine.yield %alloc : memref<10xf32>
    }
    return %0 : memref<10xf32>
  }
}

