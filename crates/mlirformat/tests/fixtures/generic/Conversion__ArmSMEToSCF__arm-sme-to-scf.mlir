"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xi32>, memref<?x?xi32>) -> (), sym_name = "arm_sme_tile_store_hor"}> ({
  ^bb0(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (vector<[4]x[4]xi32>, memref<?x?xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xi32>, memref<?x?xi32>) -> (), sym_name = "arm_sme_tile_store_ver"}> ({
  ^bb0(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0) <{layout = #arm_sme.layout<vertical>, operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (vector<[4]x[4]xi32>, memref<?x?xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xi32>, memref<?x?xi32>) -> (), sym_name = "arm_sme_tile_store_hor_with_mask"}> ({
  ^bb0(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 2 : index}> : () -> index
    %2 = "arith.constant"() <{value = 3 : index}> : () -> index
    %3 = "vector.create_mask"(%2, %1) : (index, index) -> vector<[4]x[4]xi1>
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0, %3) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 2, 1>}> : (vector<[4]x[4]xi32>, memref<?x?xi32>, index, index, vector<[4]x[4]xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
