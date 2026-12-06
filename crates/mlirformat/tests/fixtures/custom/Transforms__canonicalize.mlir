module {
  func.func @view(%arg0: index) -> (f32, f32, f32, f32) {
    %alloc = memref.alloc() : memref<2048xi8>
    %c0 = arith.constant 0 : index
    %c7 = arith.constant 7 : index
    %c11 = arith.constant 11 : index
    %c15 = arith.constant 15 : index
    %view = memref.view %alloc[%c15][%c7, %c11] : memref<2048xi8> to memref<?x?xf32>
    %0 = memref.load %view[%c0, %c0] : memref<?x?xf32>
    %view_0 = memref.view %alloc[%c15][%arg0, %arg0, %c7] : memref<2048xi8> to memref<?x?x?xf32>
    %1 = memref.load %view_0[%c0, %c0, %c0] : memref<?x?x?xf32>
    %view_1 = memref.view %alloc[%c15][%c7] : memref<2048xi8> to memref<?x4xf32>
    %2 = memref.load %view_1[%c0, %c0] : memref<?x4xf32>
    %cast = memref.cast %alloc : memref<2048xi8> to memref<?xi8>
    %view_2 = memref.view %cast[%c15][%c15, %c7] : memref<?xi8> to memref<?x?xf32>
    %3 = memref.load %view_2[%c0, %c0] : memref<?x?xf32>
    return %0, %1, %2, %3 : f32, f32, f32, f32
  }
}

// -----
module {
  func.func @divi_signed_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.divsi %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @divi_unsigned_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.divui %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_divi_signed_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.divsi %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
  func.func @tensor_divi_unsigned_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.divui %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
}

// -----
module {
  func.func @arith.floordivsi_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.floordivsi %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_arith.floordivsi_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.floordivsi %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
  func.func @arith.floordivsi_by_one_overflow() -> i64 {
    %c-1_i64 = arith.constant -1 : i64
    %c-9223372036854775808_i64 = arith.constant -9223372036854775808 : i64
    %0 = arith.floordivsi %c-9223372036854775808_i64, %c-1_i64 : i64
    return %0 : i64
  }
}

// -----
module {
  func.func @arith.ceildivsi_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.ceildivsi %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_arith.ceildivsi_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.ceildivsi %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
}

// -----
module {
  func.func @arith.ceildivui_by_one(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = arith.ceildivui %arg0, %c1_i32 : i32
    return %0 : i32
  }
  func.func @tensor_arith.ceildivui_by_one(%arg0: tensor<4x5xi32>) -> tensor<4x5xi32> {
    %cst = arith.constant dense<1> : tensor<4x5xi32>
    %0 = arith.ceildivui %arg0, %cst : tensor<4x5xi32>
    return %0 : tensor<4x5xi32>
  }
}

// -----
module {
  func.func @memref_cast_folding_subview(%arg0: memref<4x5xf32>, %arg1: index) -> memref<?x?xf32, strided<[?, ?], offset: ?>> {
    %cast = memref.cast %arg0 : memref<4x5xf32> to memref<?x?xf32>
    %subview = memref.subview %cast[%arg1, %arg1] [%arg1, %arg1] [%arg1, %arg1] : memref<?x?xf32> to memref<?x?xf32, strided<[?, ?], offset: ?>>
    return %subview : memref<?x?xf32, strided<[?, ?], offset: ?>>
  }
}

// -----
module {
  func.func @memref_cast_folding_subview_static(%arg0: memref<16x16xf32>, %arg1: index, %arg2: index) -> memref<3x4xf32, strided<[?, 1]>> {
    %cast = memref.cast %arg0 : memref<16x16xf32> to memref<?x?xf32>
    %subview = memref.subview %cast[0, 0] [3, 4] [1, 1] : memref<?x?xf32> to memref<3x4xf32, strided<[?, 1]>>
    return %subview : memref<3x4xf32, strided<[?, 1]>>
  }
}

// -----
module {
  func.func @slice(%arg0: tensor<8x16x4xf32>, %arg1: index, %arg2: index) -> tensor<?x?x?xf32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c7 = arith.constant 7 : index
    %c11 = arith.constant 11 : index
    %extracted_slice = tensor.extract_slice %arg0[%c0, %c0, %c0] [%c7, %c11, %c2] [%c1, %c1, %c1] : tensor<8x16x4xf32> to tensor<?x?x?xf32>
    %extracted_slice_0 = tensor.extract_slice %extracted_slice[%c0, %c0, %c0] [%c2, %arg1, %c2] [%c1, %c1, %c1] : tensor<?x?x?xf32> to tensor<?x?x?xf32>
    return %extracted_slice_0 : tensor<?x?x?xf32>
  }
}

// -----
module {
  func.func @fold_trunci(%arg0: i1) -> i1 {
    %0 = arith.extui %arg0 : i1 to i8
    %1 = arith.trunci %0 : i8 to i1
    return %1 : i1
  }
}

// -----
module {
  func.func @fold_trunci_vector(%arg0: vector<4xi1>) -> vector<4xi1> {
    %0 = arith.extui %arg0 : vector<4xi1> to vector<4xi8>
    %1 = arith.trunci %0 : vector<4xi8> to vector<4xi1>
    return %1 : vector<4xi1>
  }
}

// -----
module {
  func.func @fold_trunci(%arg0: i1) -> i2 {
    %0 = arith.extui %arg0 : i1 to i8
    %1 = arith.trunci %0 : i8 to i2
    return %1 : i2
  }
}

// -----
module {
  func.func @fold_trunci_vector(%arg0: vector<4xi1>) -> vector<4xi2> {
    %0 = arith.extui %arg0 : vector<4xi1> to vector<4xi8>
    %1 = arith.trunci %0 : vector<4xi8> to vector<4xi2>
    return %1 : vector<4xi2>
  }
}

// -----
module {
  func.func @fold_trunci_sexti(%arg0: i1) -> i1 {
    %0 = arith.extsi %arg0 : i1 to i8
    %1 = arith.trunci %0 : i8 to i1
    return %1 : i1
  }
  func.func @simple_clone_elimination() -> memref<5xf32> {
    %alloc = memref.alloc() : memref<5xf32>
    %0 = bufferization.clone %alloc : memref<5xf32> to memref<5xf32>
    memref.dealloc %0 : memref<5xf32>
    return %alloc : memref<5xf32>
  }
}

// -----
module {
  func.func @clone_loop_alloc(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<2xf32>, %arg4: memref<2xf32>) {
    %alloc = memref.alloc() : memref<2xf32>
    memref.dealloc %alloc : memref<2xf32>
    %0 = bufferization.clone %arg3 : memref<2xf32> to memref<2xf32>
    %1 = scf.for %arg5 = %arg0 to %arg1 step %arg2 iter_args(%arg6 = %0) -> (memref<2xf32>) {
      %2 = arith.cmpi eq, %arg5, %arg1 : index
      memref.dealloc %arg6 : memref<2xf32>
      %alloc_0 = memref.alloc() : memref<2xf32>
      %3 = bufferization.clone %alloc_0 : memref<2xf32> to memref<2xf32>
      memref.dealloc %alloc_0 : memref<2xf32>
      %4 = bufferization.clone %3 : memref<2xf32> to memref<2xf32>
      memref.dealloc %3 : memref<2xf32>
      scf.yield %4 : memref<2xf32>
    }
    memref.copy %1, %arg4 : memref<2xf32> to memref<2xf32>
    memref.dealloc %1 : memref<2xf32>
    return
  }
}

// -----
module {
  func.func @clone_nested_region(%arg0: index, %arg1: index, %arg2: index) -> memref<?x?xf32> {
    %0 = arith.cmpi eq, %arg0, %arg1 : index
    %1 = arith.cmpi eq, %arg0, %arg1 : index
    %alloc = memref.alloc(%arg0, %arg0) : memref<?x?xf32>
    %2 = scf.if %1 -> (memref<?x?xf32>) {
      %3 = scf.if %0 -> (memref<?x?xf32>) {
        %5 = bufferization.clone %alloc : memref<?x?xf32> to memref<?x?xf32>
        scf.yield %5 : memref<?x?xf32>
      } else {
        %alloc_0 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
        %5 = bufferization.clone %alloc_0 : memref<?x?xf32> to memref<?x?xf32>
        memref.dealloc %alloc_0 : memref<?x?xf32>
        scf.yield %5 : memref<?x?xf32>
      }
      %4 = bufferization.clone %3 : memref<?x?xf32> to memref<?x?xf32>
      memref.dealloc %3 : memref<?x?xf32>
      scf.yield %4 : memref<?x?xf32>
    } else {
      %alloc_0 = memref.alloc(%arg1, %arg1) : memref<?x?xf32>
      %3 = bufferization.clone %alloc_0 : memref<?x?xf32> to memref<?x?xf32>
      memref.dealloc %alloc_0 : memref<?x?xf32>
      scf.yield %3 : memref<?x?xf32>
    }
    memref.dealloc %alloc : memref<?x?xf32>
    return %2 : memref<?x?xf32>
  }
}

// -----
module {
  func.func @test_materialize_failure() -> i64 {
    %idx1234 = index.constant 1234
    %0 = index.castu %idx1234 : index to i64
    return %0 : i64
  }
}

