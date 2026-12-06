"builtin.module"() ({
  "func.func"() <{function_type = (index) -> (f32, f32, f32, f32), sym_name = "view"}> ({
  ^bb0(%arg0: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2048xi8>
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 7 : index}> : () -> index
    %3 = "arith.constant"() <{value = 11 : index}> : () -> index
    %4 = "arith.constant"() <{value = 15 : index}> : () -> index
    %5 = "memref.view"(%0, %4, %2, %3) : (memref<2048xi8>, index, index, index) -> memref<?x?xf32>
    %6 = "memref.load"(%5, %1, %1) : (memref<?x?xf32>, index, index) -> f32
    %7 = "memref.view"(%0, %4, %arg0, %arg0, %2) : (memref<2048xi8>, index, index, index, index) -> memref<?x?x?xf32>
    %8 = "memref.load"(%7, %1, %1, %1) : (memref<?x?x?xf32>, index, index, index) -> f32
    %9 = "memref.view"(%0, %4, %2) : (memref<2048xi8>, index, index) -> memref<?x4xf32>
    %10 = "memref.load"(%9, %1, %1) : (memref<?x4xf32>, index, index) -> f32
    %11 = "memref.cast"(%0) : (memref<2048xi8>) -> memref<?xi8>
    %12 = "memref.view"(%11, %4, %4, %2) : (memref<?xi8>, index, index, index) -> memref<?x?xf32>
    %13 = "memref.load"(%12, %1, %1) : (memref<?x?xf32>, index, index) -> f32
    "func.return"(%6, %8, %10, %13) : (f32, f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "divi_signed_by_one"}> ({
  ^bb0(%arg3: i32):
    %6 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %7 = "arith.divsi"(%arg3, %6) : (i32, i32) -> i32
    "func.return"(%7) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "divi_unsigned_by_one"}> ({
  ^bb0(%arg2: i32):
    %4 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %5 = "arith.divui"(%arg2, %4) : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_divi_signed_by_one"}> ({
  ^bb0(%arg1: tensor<4x5xi32>):
    %2 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %3 = "arith.divsi"(%arg1, %2) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%3) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_divi_unsigned_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %0 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %1 = "arith.divui"(%arg0, %0) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%1) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "arith.floordivsi_by_one"}> ({
  ^bb0(%arg1: i32):
    %5 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %6 = "arith.floordivsi"(%arg1, %5) : (i32, i32) -> i32
    "func.return"(%6) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_arith.floordivsi_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %3 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %4 = "arith.floordivsi"(%arg0, %3) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%4) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "arith.floordivsi_by_one_overflow"}> ({
    %0 = "arith.constant"() <{value = -1 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = -9223372036854775808 : i64}> : () -> i64
    %2 = "arith.floordivsi"(%1, %0) : (i64, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "arith.ceildivsi_by_one"}> ({
  ^bb0(%arg1: i32):
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.ceildivsi"(%arg1, %2) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_arith.ceildivsi_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %0 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %1 = "arith.ceildivsi"(%arg0, %0) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%1) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "arith.ceildivui_by_one"}> ({
  ^bb0(%arg1: i32):
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.ceildivui"(%arg1, %2) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xi32>) -> tensor<4x5xi32>, sym_name = "tensor_arith.ceildivui_by_one"}> ({
  ^bb0(%arg0: tensor<4x5xi32>):
    %0 = "arith.constant"() <{value = dense<1> : tensor<4x5xi32>}> : () -> tensor<4x5xi32>
    %1 = "arith.ceildivui"(%arg0, %0) : (tensor<4x5xi32>, tensor<4x5xi32>) -> tensor<4x5xi32>
    "func.return"(%1) : (tensor<4x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (memref<4x5xf32>, index) -> memref<?x?xf32, strided<[?, ?], offset: ?>>, sym_name = "memref_cast_folding_subview"}> ({
  ^bb0(%arg0: memref<4x5xf32>, %arg1: index):
    %0 = "memref.cast"(%arg0) : (memref<4x5xf32>) -> memref<?x?xf32>
    %1 = "memref.subview"(%0, %arg1, %arg1, %arg1, %arg1, %arg1, %arg1) <{operandSegmentSizes = array<i32: 1, 2, 2, 2>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, -9223372036854775808>}> : (memref<?x?xf32>, index, index, index, index, index, index) -> memref<?x?xf32, strided<[?, ?], offset: ?>>
    "func.return"(%1) : (memref<?x?xf32, strided<[?, ?], offset: ?>>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (memref<16x16xf32>, index, index) -> memref<3x4xf32, strided<[?, 1]>>, sym_name = "memref_cast_folding_subview_static"}> ({
  ^bb0(%arg0: memref<16x16xf32>, %arg1: index, %arg2: index):
    %0 = "memref.cast"(%arg0) : (memref<16x16xf32>) -> memref<?x?xf32>
    %1 = "memref.subview"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 3, 4>, static_strides = array<i64: 1, 1>}> : (memref<?x?xf32>) -> memref<3x4xf32, strided<[?, 1]>>
    "func.return"(%1) : (memref<3x4xf32, strided<[?, 1]>>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x16x4xf32>, index, index) -> tensor<?x?x?xf32>, sym_name = "slice"}> ({
  ^bb0(%arg0: tensor<8x16x4xf32>, %arg1: index, %arg2: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 7 : index}> : () -> index
    %4 = "arith.constant"() <{value = 11 : index}> : () -> index
    %5 = "tensor.extract_slice"(%arg0, %0, %0, %0, %3, %4, %2, %1, %1, %1) <{operandSegmentSizes = array<i32: 1, 3, 3, 3>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>}> : (tensor<8x16x4xf32>, index, index, index, index, index, index, index, index, index) -> tensor<?x?x?xf32>
    %6 = "tensor.extract_slice"(%5, %0, %0, %0, %2, %arg1, %2, %1, %1, %1) <{operandSegmentSizes = array<i32: 1, 3, 3, 3>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>}> : (tensor<?x?x?xf32>, index, index, index, index, index, index, index, index, index) -> tensor<?x?x?xf32>
    "func.return"(%6) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i1, sym_name = "fold_trunci"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extui"(%arg0) : (i1) -> i8
    %1 = "arith.trunci"(%0) <{overflowFlags = #arith.overflow<none>}> : (i8) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi1>) -> vector<4xi1>, sym_name = "fold_trunci_vector"}> ({
  ^bb0(%arg0: vector<4xi1>):
    %0 = "arith.extui"(%arg0) : (vector<4xi1>) -> vector<4xi8>
    %1 = "arith.trunci"(%0) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi8>) -> vector<4xi1>
    "func.return"(%1) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i2, sym_name = "fold_trunci"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extui"(%arg0) : (i1) -> i8
    %1 = "arith.trunci"(%0) <{overflowFlags = #arith.overflow<none>}> : (i8) -> i2
    "func.return"(%1) : (i2) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi1>) -> vector<4xi2>, sym_name = "fold_trunci_vector"}> ({
  ^bb0(%arg0: vector<4xi1>):
    %0 = "arith.extui"(%arg0) : (vector<4xi1>) -> vector<4xi8>
    %1 = "arith.trunci"(%0) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi8>) -> vector<4xi2>
    "func.return"(%1) : (vector<4xi2>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i1, sym_name = "fold_trunci_sexti"}> ({
  ^bb0(%arg0: i1):
    %2 = "arith.extsi"(%arg0) : (i1) -> i8
    %3 = "arith.trunci"(%2) <{overflowFlags = #arith.overflow<none>}> : (i8) -> i1
    "func.return"(%3) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> memref<5xf32>, sym_name = "simple_clone_elimination"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5xf32>
    %1 = "bufferization.clone"(%0) : (memref<5xf32>) -> memref<5xf32>
    "memref.dealloc"(%1) : (memref<5xf32>) -> ()
    "func.return"(%0) : (memref<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, memref<2xf32>, memref<2xf32>) -> (), sym_name = "clone_loop_alloc"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<2xf32>, %arg4: memref<2xf32>):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    "memref.dealloc"(%0) : (memref<2xf32>) -> ()
    %1 = "bufferization.clone"(%arg3) : (memref<2xf32>) -> memref<2xf32>
    %2 = "scf.for"(%arg0, %arg1, %arg2, %1) ({
    ^bb0(%arg5: index, %arg6: memref<2xf32>):
      %3 = "arith.cmpi"(%arg5, %arg1) <{predicate = 0 : i64}> : (index, index) -> i1
      "memref.dealloc"(%arg6) : (memref<2xf32>) -> ()
      %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
      %5 = "bufferization.clone"(%4) : (memref<2xf32>) -> memref<2xf32>
      "memref.dealloc"(%4) : (memref<2xf32>) -> ()
      %6 = "bufferization.clone"(%5) : (memref<2xf32>) -> memref<2xf32>
      "memref.dealloc"(%5) : (memref<2xf32>) -> ()
      "scf.yield"(%6) : (memref<2xf32>) -> ()
    }) : (index, index, index, memref<2xf32>) -> memref<2xf32>
    "memref.copy"(%2, %arg4) : (memref<2xf32>, memref<2xf32>) -> ()
    "memref.dealloc"(%2) : (memref<2xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> memref<?x?xf32>, sym_name = "clone_nested_region"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    %0 = "arith.cmpi"(%arg0, %arg1) <{predicate = 0 : i64}> : (index, index) -> i1
    %1 = "arith.cmpi"(%arg0, %arg1) <{predicate = 0 : i64}> : (index, index) -> i1
    %2 = "memref.alloc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %3 = "scf.if"(%1) ({
      %6 = "scf.if"(%0) ({
        %10 = "bufferization.clone"(%2) : (memref<?x?xf32>) -> memref<?x?xf32>
        "scf.yield"(%10) : (memref<?x?xf32>) -> ()
      }, {
        %8 = "memref.alloc"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
        %9 = "bufferization.clone"(%8) : (memref<?x?xf32>) -> memref<?x?xf32>
        "memref.dealloc"(%8) : (memref<?x?xf32>) -> ()
        "scf.yield"(%9) : (memref<?x?xf32>) -> ()
      }) : (i1) -> memref<?x?xf32>
      %7 = "bufferization.clone"(%6) : (memref<?x?xf32>) -> memref<?x?xf32>
      "memref.dealloc"(%6) : (memref<?x?xf32>) -> ()
      "scf.yield"(%7) : (memref<?x?xf32>) -> ()
    }, {
      %4 = "memref.alloc"(%arg1, %arg1) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
      %5 = "bufferization.clone"(%4) : (memref<?x?xf32>) -> memref<?x?xf32>
      "memref.dealloc"(%4) : (memref<?x?xf32>) -> ()
      "scf.yield"(%5) : (memref<?x?xf32>) -> ()
    }) : (i1) -> memref<?x?xf32>
    "memref.dealloc"(%2) : (memref<?x?xf32>) -> ()
    "func.return"(%3) : (memref<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i64, sym_name = "test_materialize_failure"}> ({
    %0 = "index.constant"() <{value = 1234 : index}> : () -> index
    %1 = "index.castu"(%0) : (index) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
