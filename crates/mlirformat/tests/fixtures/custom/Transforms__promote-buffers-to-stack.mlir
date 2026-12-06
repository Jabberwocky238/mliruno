module {
  func.func @dynamicRanked(%arg0: memref<*xf32>) {
    %0 = memref.rank %arg0 : memref<*xf32>
    %alloc = memref.alloc(%0) : memref<?xindex>
    return
  }
}

// -----
module {
  func.func @dynamicRanked2D(%arg0: memref<*xf32>) {
    %0 = memref.rank %arg0 : memref<*xf32>
    %alloc = memref.alloc(%0, %0) : memref<?x?xindex>
    return
  }
}

// -----
module {
  func.func @dynamicNoRank(%arg0: index) {
    %alloc = memref.alloc(%arg0) : memref<?xindex>
    return
  }
}

// -----
module {
  func.func @emptyUsesValue(%arg0: memref<4xf32>) {
    %alloc = memref.alloc() : memref<4xf32>
    return
  }
}

// -----
module {
  func.func @nested_region_control_flow(%arg0: index, %arg1: index) -> memref<?x?xf32> {
    %0 = arith.cmpi eq, %arg0, %arg1 : index
    %alloc = memref.alloc(%arg0, %arg0) : memref<?x?xf32>
    %1 = scf.if %0 -> (memref<?x?xf32>) {
      scf.yield %alloc : memref<?x?xf32>
    } else {
      %alloc_0 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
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
  func.func @indexElementType() {
    %alloc = memref.alloc() : memref<4xindex>
    return
  }
}

// -----
module attributes {dlti.dl_spec = #dlti.dl_spec<index = 256 : i64>} {
  func.func @bigIndexElementType() {
    %alloc = memref.alloc() {alignment = 64 : i64, custom_attr} : memref<4xindex>
    return
  }
}

// -----
module {
  func.func @huge_static_memref() {
    %alloc = memref.alloc() : memref<3090540x3090540x3090540xi32>
    return
  }
}

// -----
module {
  func.func @nestedMemref() {
    %alloc = memref.alloc() : memref<1xmemref<2xf32>>
    return
  }
}

