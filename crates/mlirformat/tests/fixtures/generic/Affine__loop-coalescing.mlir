#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (64)>
#map2 = affine_map<() -> (79)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi64>) -> (), sym_name = "inner_loop_has_iter_args"}> ({
  ^bb0(%arg0: memref<?xi64>):
    %0 = "arith.constant"() <{value = 17 : index}> : () -> index
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg1: index):
      %1 = "affine.for"(%arg0) <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 1>, step = 1 : index, upperBoundMap = #map1}> ({
      ^bb0(%arg2: index, %arg3: memref<?xi64>):
        %2 = "arith.remui"(%arg2, %0) : (index, index) -> index
        %3 = "arith.index_cast"(%arg2) : (index) -> i64
        "memref.store"(%3, %arg3, %2) : (i64, memref<?xi64>, index) -> ()
        "affine.yield"(%arg3) : (memref<?xi64>) -> ()
      }) : (memref<?xi64>) -> memref<?xi64>
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
