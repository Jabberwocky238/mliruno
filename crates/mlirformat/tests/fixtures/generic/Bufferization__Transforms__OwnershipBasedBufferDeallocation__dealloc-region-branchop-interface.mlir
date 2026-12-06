"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> memref<?x?xf32>, sym_name = "nested_region_control_flow_div"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.cmpi"(%arg0, %arg1) <{predicate = 0 : i64}> : (index, index) -> i1
    %1 = "memref.alloc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %2 = "scf.if"(%0) ({
      "scf.yield"(%1) : (memref<?x?xf32>) -> ()
    }, {
      %3 = "memref.alloc"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
      "scf.yield"(%3) : (memref<?x?xf32>) -> ()
    }) : (i1) -> memref<?x?xf32>
    "func.return"(%2) : (memref<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index, f32) -> memref<?x?xf32>, sym_name = "nestedRegionControlFlowAlloca"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: f32):
    %0 = "arith.cmpi"(%arg0, %arg1) <{predicate = 0 : i64}> : (index, index) -> i1
    %1 = "memref.alloc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %2 = "scf.if"(%0) ({
      "scf.yield"(%1) : (memref<?x?xf32>) -> ()
    }, {
      %3 = "memref.alloca"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
      %4 = "arith.constant"() <{value = 0 : index}> : () -> index
      "memref.store"(%arg2, %3, %4, %4) : (f32, memref<?x?xf32>, index, index) -> ()
      "scf.yield"(%1) : (memref<?x?xf32>) -> ()
    }) : (i1) -> memref<?x?xf32>
    "func.return"(%2) : (memref<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, memref<2xf32>) -> memref<2xf32>, sym_name = "loop_nested_if_alloc"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<2xf32>):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    %1 = "scf.for"(%arg0, %arg1, %arg2, %arg3) ({
    ^bb0(%arg4: index, %arg5: memref<2xf32>):
      %2 = "arith.cmpi"(%arg4, %arg1) <{predicate = 0 : i64}> : (index, index) -> i1
      %3 = "scf.if"(%2) ({
        %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
        "scf.yield"(%4) : (memref<2xf32>) -> ()
      }, {
        "scf.yield"(%0) : (memref<2xf32>) -> ()
      }) : (i1) -> memref<2xf32>
      "scf.yield"(%3) : (memref<2xf32>) -> ()
    }) : (index, index, index, memref<2xf32>) -> memref<2xf32>
    "func.return"(%1) : (memref<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "affine_loop"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024xf32>
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "affine.for"(%1) <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 1>, step = 2 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index, %arg1: f32):
      %3 = "affine.load"(%0, %arg0) <{map = #map}> : (memref<1024xf32>, index) -> f32
      %4 = "arith.addf"(%arg1, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "affine.yield"(%4) : (f32) -> ()
    }) : (f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#set = affine_set<() : (0 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> memref<10xf32>, sym_name = "test_affine_if_1"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "affine.if"() <{condition = #set}> ({
      %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      "affine.yield"(%1) : (memref<10xf32>) -> ()
    }, {
      "affine.yield"(%arg0) : (memref<10xf32>) -> ()
    }) : () -> memref<10xf32>
    "func.return"(%0) : (memref<10xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#set = affine_set<() : (0 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> memref<10xf32>, sym_name = "test_affine_if_2"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    %1 = "affine.if"() <{condition = #set}> ({
      "affine.yield"(%0) : (memref<10xf32>) -> ()
    }, {
      %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      "affine.yield"(%2) : (memref<10xf32>) -> ()
    }) : () -> memref<10xf32>
    "func.return"(%1) : (memref<10xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#set = affine_set<() : (0 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> memref<10xf32>, sym_name = "test_affine_if_3"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    %1 = "affine.if"() <{condition = #set}> ({
      %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      "affine.yield"(%2) : (memref<10xf32>) -> ()
    }, {
      "affine.yield"(%0) : (memref<10xf32>) -> ()
    }) : () -> memref<10xf32>
    "func.return"(%1) : (memref<10xf32>) -> ()
  }) : () -> ()
}) : () -> ()
