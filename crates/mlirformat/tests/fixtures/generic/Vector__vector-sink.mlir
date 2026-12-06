"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> vector<1x4xindex>, sym_name = "broadcast_scalar_with_bcast"}> ({
  ^bb0(%arg2: index, %arg3: index):
    %3 = "vector.broadcast"(%arg2) : (index) -> vector<1x4xindex>
    %4 = "vector.broadcast"(%arg3) : (index) -> vector<1x4xindex>
    %5 = "arith.addi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (vector<1x4xindex>, vector<1x4xindex>) -> vector<1x4xindex>
    "func.return"(%5) : (vector<1x4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> vector<1x[4]xindex>, sym_name = "broadcast_scalar_with_bcast_scalable"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "vector.broadcast"(%arg0) : (index) -> vector<1x[4]xindex>
    %1 = "vector.broadcast"(%arg1) : (index) -> vector<1x[4]xindex>
    %2 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (vector<1x[4]xindex>, vector<1x[4]xindex>) -> vector<1x[4]xindex>
    "func.return"(%2) : (vector<1x[4]xindex>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> vector<1x4xindex>, sym_name = "broadcast_scalar_with_bcast_and_splat"}> ({
  ^bb0(%arg2: index, %arg3: index):
    %3 = "vector.broadcast"(%arg2) : (index) -> vector<1x4xindex>
    %4 = "vector.broadcast"(%arg3) : (index) -> vector<1x4xindex>
    %5 = "arith.addi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (vector<1x4xindex>, vector<1x4xindex>) -> vector<1x4xindex>
    "func.return"(%5) : (vector<1x4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> vector<1x[4]xindex>, sym_name = "broadcast_scalar_with_bcast_and_splat_scalable"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "vector.broadcast"(%arg0) : (index) -> vector<1x[4]xindex>
    %1 = "vector.broadcast"(%arg1) : (index) -> vector<1x[4]xindex>
    %2 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (vector<1x[4]xindex>, vector<1x[4]xindex>) -> vector<1x[4]xindex>
    "func.return"(%2) : (vector<1x[4]xindex>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>) -> vector<3x4xf32>, sym_name = "broadcast_vector"}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: vector<4xf32>):
    %3 = "vector.broadcast"(%arg2) : (vector<4xf32>) -> vector<3x4xf32>
    %4 = "vector.broadcast"(%arg3) : (vector<4xf32>) -> vector<3x4xf32>
    %5 = "arith.addf"(%3, %4) <{fastmath = #arith.fastmath<none>}> : (vector<3x4xf32>, vector<3x4xf32>) -> vector<3x4xf32>
    "func.return"(%5) : (vector<3x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<[4]xf32>, vector<[4]xf32>) -> vector<3x[4]xf32>, sym_name = "broadcast_vector_scalable"}> ({
  ^bb0(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>):
    %0 = "vector.broadcast"(%arg0) : (vector<[4]xf32>) -> vector<3x[4]xf32>
    %1 = "vector.broadcast"(%arg1) : (vector<[4]xf32>) -> vector<3x[4]xf32>
    %2 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<3x[4]xf32>, vector<3x[4]xf32>) -> vector<3x[4]xf32>
    "func.return"(%2) : (vector<3x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<4xindex>) -> vector<1x4xindex>, sym_name = "broadcast_scalar_and_vec"}> ({
  ^bb0(%arg2: index, %arg3: vector<4xindex>):
    %3 = "vector.broadcast"(%arg2) : (index) -> vector<1x4xindex>
    %4 = "vector.broadcast"(%arg3) : (vector<4xindex>) -> vector<1x4xindex>
    %5 = "arith.addi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (vector<1x4xindex>, vector<1x4xindex>) -> vector<1x4xindex>
    "func.return"(%5) : (vector<1x4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, vector<[4]xindex>) -> vector<1x[4]xindex>, sym_name = "broadcast_scalar_and_vec_scalable"}> ({
  ^bb0(%arg0: index, %arg1: vector<[4]xindex>):
    %0 = "vector.broadcast"(%arg0) : (index) -> vector<1x[4]xindex>
    %1 = "vector.broadcast"(%arg1) : (vector<[4]xindex>) -> vector<1x[4]xindex>
    %2 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (vector<1x[4]xindex>, vector<1x[4]xindex>) -> vector<1x[4]xindex>
    "func.return"(%2) : (vector<1x[4]xindex>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<4xi32>) -> vector<4xi32>, sym_name = "broadcast_vector_and_scalar"}> ({
  ^bb0(%arg2: i32, %arg3: vector<4xi32>):
    %2 = "vector.broadcast"(%arg2) : (i32) -> vector<4xi32>
    %3 = "arith.addi"(%2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%3) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "broadcast_vector_and_scalar_scalable"}> ({
  ^bb0(%arg0: i32, %arg1: vector<[4]xi32>):
    %0 = "vector.broadcast"(%arg0) : (i32) -> vector<[4]xi32>
    %1 = "arith.addi"(%0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%1) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> vector<2x2xf32>, sym_name = "negative_not_elementwise"}> ({
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %3 = "vector.broadcast"(%0) : (f32) -> vector<2x2xf32>
    %4 = "vector.broadcast"(%1) : (f32) -> vector<2x2xf32>
    %5 = "vector.broadcast"(%2) : (f32) -> vector<2x2xf32>
    %6 = "vector.contract"(%3, %4, %5) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map, #map1, #map2], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<2x2xf32>, vector<2x2xf32>, vector<2x2xf32>) -> vector<2x2xf32>
    "func.return"(%6) : (vector<2x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> vector<1xi1>, sym_name = "source_and_result_mismatch"}> ({
  ^bb0(%arg0: f32):
    %0 = "vector.broadcast"(%arg0) : (f32) -> vector<1xf32>
    %1 = "arith.cmpf"(%0, %0) <{fastmath = #arith.fastmath<none>, predicate = 14 : i64}> : (vector<1xf32>, vector<1xf32>) -> vector<1xi1>
    "func.return"(%1) : (vector<1xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> vector<1xf32>, sym_name = "negative_op_only_supports_vectors"}> ({
  ^bb0(%arg0: f32):
    %0 = "vector.broadcast"(%arg0) : (f32) -> vector<1xf32>
    %1 = "vector.fma"(%0, %0, %0) : (vector<1xf32>, vector<1xf32>, vector<1xf32>) -> vector<1xf32>
    "func.return"(%1) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1x4xindex>, sym_name = "broadcast_scalar_and_splat_const"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.broadcast"(%arg0) : (index) -> vector<1x4xindex>
    %1 = "arith.constant"() <{value = dense<2> : vector<1x4xindex>}> : () -> vector<1x4xindex>
    %2 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (vector<1x4xindex>, vector<1x4xindex>) -> vector<1x4xindex>
    "func.return"(%2) : (vector<1x4xindex>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1x4xindex>, sym_name = "broadcast_scalar_and_splat_const_const_first"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.broadcast"(%arg0) : (index) -> vector<1x4xindex>
    %1 = "arith.constant"() <{value = dense<2> : vector<1x4xindex>}> : () -> vector<1x4xindex>
    %2 = "arith.subi"(%1, %0) <{overflowFlags = #arith.overflow<none>}> : (vector<1x4xindex>, vector<1x4xindex>) -> vector<1x4xindex>
    "func.return"(%2) : (vector<1x4xindex>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<3x4xf32>, sym_name = "broadcast_vector_and_splat_const"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "vector.broadcast"(%arg0) : (vector<4xf32>) -> vector<3x4xf32>
    %1 = "arith.constant"() <{value = dense<2.000000e+00> : vector<3x4xf32>}> : () -> vector<3x4xf32>
    %2 = "arith.mulf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<3x4xf32>, vector<3x4xf32>) -> vector<3x4xf32>
    "func.return"(%2) : (vector<3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1x4xindex>, sym_name = "negative_broadcast_with_non_splat_const"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.broadcast"(%arg0) : (index) -> vector<1x4xindex>
    %1 = "arith.constant"() <{value = dense<[[0, 1, 2, 3]]> : vector<1x4xindex>}> : () -> vector<1x4xindex>
    %2 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (vector<1x4xindex>, vector<1x4xindex>) -> vector<1x4xindex>
    "func.return"(%2) : (vector<1x4xindex>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f16) -> vector<1x4xf32>, sym_name = "broadcast_scalar_mixed_type"}> ({
  ^bb0(%arg0: f16):
    %0 = "vector.broadcast"(%arg0) : (f16) -> vector<1x4xf16>
    %1 = "arith.extf"(%0) : (vector<1x4xf16>) -> vector<1x4xf32>
    "func.return"(%1) : (vector<1x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>) -> vector<3x4xf32>, sym_name = "broadcast_vector_mixed_type"}> ({
  ^bb0(%arg0: vector<4xf16>):
    %0 = "vector.broadcast"(%arg0) : (vector<4xf16>) -> vector<3x4xf16>
    %1 = "arith.extf"(%0) : (vector<3x4xf16>) -> vector<3x4xf32>
    "func.return"(%1) : (vector<3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> vector<1x4xf32>, sym_name = "broadcast_scalar_and_splat_const_mixed_type"}> ({
  ^bb0(%arg0: f32):
    %0 = "vector.broadcast"(%arg0) : (f32) -> vector<1x4xf32>
    %1 = "arith.constant"() <{value = dense<3> : vector<1x4xi32>}> : () -> vector<1x4xi32>
    %2 = "math.fpowi"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<1x4xf32>, vector<1x4xi32>) -> vector<1x4xf32>
    "func.return"(%2) : (vector<1x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<3x4xf32>, sym_name = "broadcast_vector_and_splat_const_mixed_type"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "vector.broadcast"(%arg0) : (vector<4xf32>) -> vector<3x4xf32>
    %1 = "arith.constant"() <{value = dense<3> : vector<3x4xi32>}> : () -> vector<3x4xi32>
    %2 = "math.fpowi"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<3x4xf32>, vector<3x4xi32>) -> vector<3x4xf32>
    "func.return"(%2) : (vector<3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi8>) -> vector<2x4xi32>, sym_name = "broadcast_vector_extsi"}> ({
  ^bb0(%arg0: vector<4xi8>):
    %0 = "vector.broadcast"(%arg0) : (vector<4xi8>) -> vector<2x4xi8>
    %1 = "arith.extsi"(%0) : (vector<2x4xi8>) -> vector<2x4xi32>
    "func.return"(%1) : (vector<2x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi8>) -> vector<2x[4]xi32>, sym_name = "broadcast_vector_extsi_scalable"}> ({
  ^bb0(%arg0: vector<[4]xi8>):
    %0 = "vector.broadcast"(%arg0) : (vector<[4]xi8>) -> vector<2x[4]xi8>
    %1 = "arith.extsi"(%0) : (vector<2x[4]xi8>) -> vector<2x[4]xi32>
    "func.return"(%1) : (vector<2x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> vector<2x4xi32>, sym_name = "broadcast_scalar_extsi"}> ({
  ^bb0(%arg0: i8):
    %0 = "vector.broadcast"(%arg0) : (i8) -> vector<2x4xi8>
    %1 = "arith.extsi"(%0) : (vector<2x4xi8>) -> vector<2x4xi32>
    "func.return"(%1) : (vector<2x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> vector<2x[4]xi32>, sym_name = "broadcast_scalar_extsi_scalable"}> ({
  ^bb0(%arg0: i8):
    %0 = "vector.broadcast"(%arg0) : (i8) -> vector<2x[4]xi8>
    %1 = "arith.extsi"(%0) : (vector<2x[4]xi8>) -> vector<2x[4]xi32>
    "func.return"(%1) : (vector<2x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i64) -> !llvm.array<26 x vector<7xi64>>, sym_name = "negative_broadcast_cast_non_vector_result"}> ({
  ^bb0(%arg1: i64):
    %2 = "vector.broadcast"(%arg1) : (i64) -> vector<26x7xi64>
    %3 = "builtin.unrealized_conversion_cast"(%2) : (vector<26x7xi64>) -> !llvm.array<26 x vector<7xi64>>
    "func.return"(%3) : (!llvm.array<26 x vector<7xi64>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x2xi8>) -> vector<2x4xi32>, sym_name = "transpose_extsi"}> ({
  ^bb0(%arg0: vector<4x2xi8>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<4x2xi8>) -> vector<2x4xi8>
    %1 = "arith.extsi"(%0) : (vector<2x4xi8>) -> vector<2x4xi32>
    "func.return"(%1) : (vector<2x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x2xi8>) -> vector<2x[4]xi32>, sym_name = "transpose_extsi_scalable"}> ({
  ^bb0(%arg0: vector<[4]x2xi8>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xi8>) -> vector<2x[4]xi8>
    %1 = "arith.extsi"(%0) : (vector<2x[4]xi8>) -> vector<2x[4]xi32>
    "func.return"(%1) : (vector<2x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x2xf32>, vector<4x2xf32>) -> vector<2x4xf32>, sym_name = "transpose_elementwise_same_type"}> ({
  ^bb0(%arg0: vector<4x2xf32>, %arg1: vector<4x2xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<4x2xf32>) -> vector<2x4xf32>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 1, 0>}> : (vector<4x2xf32>) -> vector<2x4xf32>
    %2 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<2x4xf32>, vector<2x4xf32>) -> vector<2x4xf32>
    "func.return"(%2) : (vector<2x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x2xf32>, vector<[4]x2xf32>) -> vector<2x[4]xf32>, sym_name = "transpose_elementwise_same_type_scalable"}> ({
  ^bb0(%arg0: vector<[4]x2xf32>, %arg1: vector<[4]x2xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xf32>) -> vector<2x[4]xf32>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xf32>) -> vector<2x[4]xf32>
    %2 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<2x[4]xf32>, vector<2x[4]xf32>) -> vector<2x[4]xf32>
    "func.return"(%2) : (vector<2x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x2xi1>, vector<4x2xf32>, vector<4x2xf32>) -> vector<2x4xf32>, sym_name = "transpose_elementwise_diff_operand_types"}> ({
  ^bb0(%arg0: vector<4x2xi1>, %arg1: vector<4x2xf32>, %arg2: vector<4x2xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<4x2xi1>) -> vector<2x4xi1>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 1, 0>}> : (vector<4x2xf32>) -> vector<2x4xf32>
    %2 = "vector.transpose"(%arg2) <{permutation = array<i64: 1, 0>}> : (vector<4x2xf32>) -> vector<2x4xf32>
    %3 = "arith.select"(%0, %1, %2) : (vector<2x4xi1>, vector<2x4xf32>, vector<2x4xf32>) -> vector<2x4xf32>
    "func.return"(%3) : (vector<2x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x2xi1>, vector<[4]x2xf32>, vector<[4]x2xf32>) -> vector<2x[4]xf32>, sym_name = "transpose_elementwise_diff_operand_types_scalable"}> ({
  ^bb0(%arg0: vector<[4]x2xi1>, %arg1: vector<[4]x2xf32>, %arg2: vector<[4]x2xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xi1>) -> vector<2x[4]xi1>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xf32>) -> vector<2x[4]xf32>
    %2 = "vector.transpose"(%arg2) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xf32>) -> vector<2x[4]xf32>
    %3 = "arith.select"(%0, %1, %2) : (vector<2x[4]xi1>, vector<2x[4]xf32>, vector<2x[4]xf32>) -> vector<2x[4]xf32>
    "func.return"(%3) : (vector<2x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x2xf32>, vector<4x2xf32>) -> vector<2x4xi1>, sym_name = "transpose_elementwise_diff_operand_result_type"}> ({
  ^bb0(%arg0: vector<4x2xf32>, %arg1: vector<4x2xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<4x2xf32>) -> vector<2x4xf32>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 1, 0>}> : (vector<4x2xf32>) -> vector<2x4xf32>
    %2 = "arith.cmpf"(%0, %1) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (vector<2x4xf32>, vector<2x4xf32>) -> vector<2x4xi1>
    "func.return"(%2) : (vector<2x4xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x2xf32>, vector<[4]x2xf32>) -> vector<2x[4]xi1>, sym_name = "transpose_elementwise_diff_operand_result_type_scalable"}> ({
  ^bb0(%arg0: vector<[4]x2xf32>, %arg1: vector<[4]x2xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xf32>) -> vector<2x[4]xf32>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 1, 0>}> : (vector<[4]x2xf32>) -> vector<2x[4]xf32>
    %2 = "arith.cmpf"(%0, %1) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (vector<2x[4]xf32>, vector<2x[4]xf32>) -> vector<2x[4]xi1>
    "func.return"(%2) : (vector<2x[4]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x6x3x2xf32>) -> vector<6x4x2x3xf32>, sym_name = "transpose_elementwise_splat_constant"}> ({
  ^bb0(%arg0: vector<4x6x3x2xf32>):
    %0 = "arith.constant"() <{value = dense<5.000000e+00> : vector<6x4x2x3xf32>}> : () -> vector<6x4x2x3xf32>
    %1 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0, 3, 2>}> : (vector<4x6x3x2xf32>) -> vector<6x4x2x3xf32>
    %2 = "arith.addf"(%1, %0) <{fastmath = #arith.fastmath<none>}> : (vector<6x4x2x3xf32>, vector<6x4x2x3xf32>) -> vector<6x4x2x3xf32>
    "func.return"(%2) : (vector<6x4x2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x6x3x2xf32>) -> vector<6x[4]x2x3xf32>, sym_name = "transpose_elementwise_splat_constant_scalable"}> ({
  ^bb0(%arg0: vector<[4]x6x3x2xf32>):
    %0 = "arith.constant"() <{value = dense<5.000000e+00> : vector<6x[4]x2x3xf32>}> : () -> vector<6x[4]x2x3xf32>
    %1 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0, 3, 2>}> : (vector<[4]x6x3x2xf32>) -> vector<6x[4]x2x3xf32>
    %2 = "arith.addf"(%1, %0) <{fastmath = #arith.fastmath<none>}> : (vector<6x[4]x2x3xf32>, vector<6x[4]x2x3xf32>) -> vector<6x[4]x2x3xf32>
    "func.return"(%2) : (vector<6x[4]x2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x6x3x2xf32>, vector<6x2x4x3xf32>) -> vector<6x4x2x3xf32>, sym_name = "transpose_elementwise_diff_map"}> ({
  ^bb0(%arg0: vector<4x6x3x2xf32>, %arg1: vector<6x2x4x3xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0, 3, 2>}> : (vector<4x6x3x2xf32>) -> vector<6x4x2x3xf32>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 0, 2, 1, 3>}> : (vector<6x2x4x3xf32>) -> vector<6x4x2x3xf32>
    %2 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<6x4x2x3xf32>, vector<6x4x2x3xf32>) -> vector<6x4x2x3xf32>
    "func.return"(%2) : (vector<6x4x2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x6x3x2xf32>, vector<6x2x[4]x3xf32>) -> vector<6x[4]x2x3xf32>, sym_name = "transpose_elementwise_diff_map_scalable"}> ({
  ^bb0(%arg0: vector<[4]x6x3x2xf32>, %arg1: vector<6x2x[4]x3xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0, 3, 2>}> : (vector<[4]x6x3x2xf32>) -> vector<6x[4]x2x3xf32>
    %1 = "vector.transpose"(%arg1) <{permutation = array<i64: 0, 2, 1, 3>}> : (vector<6x2x[4]x3xf32>) -> vector<6x[4]x2x3xf32>
    %2 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<6x[4]x2x3xf32>, vector<6x[4]x2x3xf32>) -> vector<6x[4]x2x3xf32>
    "func.return"(%2) : (vector<6x[4]x2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()
