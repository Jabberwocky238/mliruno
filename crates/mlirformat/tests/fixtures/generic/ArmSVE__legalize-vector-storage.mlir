"builtin.module"() ({
^bb0:
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[1]xi1>) -> vector<[1]xi1>, sym_name = "store_and_reload_sve_predicate_nxv1i1"}> ({
  ^bb0(%arg0: vector<[1]xi1>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<[1]xi1>>
    "memref.store"(%arg0, %0) : (vector<[1]xi1>, memref<vector<[1]xi1>>) -> ()
    %1 = "memref.load"(%0) : (memref<vector<[1]xi1>>) -> vector<[1]xi1>
    "func.return"(%1) : (vector<[1]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]xi1>) -> vector<[2]xi1>, sym_name = "store_and_reload_sve_predicate_nxv2i1"}> ({
  ^bb0(%arg0: vector<[2]xi1>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<[2]xi1>>
    "memref.store"(%arg0, %0) : (vector<[2]xi1>, memref<vector<[2]xi1>>) -> ()
    %1 = "memref.load"(%0) : (memref<vector<[2]xi1>>) -> vector<[2]xi1>
    "func.return"(%1) : (vector<[2]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi1>) -> vector<[4]xi1>, sym_name = "store_and_reload_sve_predicate_nxv4i1"}> ({
  ^bb0(%arg0: vector<[4]xi1>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<[4]xi1>>
    "memref.store"(%arg0, %0) : (vector<[4]xi1>, memref<vector<[4]xi1>>) -> ()
    %1 = "memref.load"(%0) : (memref<vector<[4]xi1>>) -> vector<[4]xi1>
    "func.return"(%1) : (vector<[4]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi1>) -> vector<[8]xi1>, sym_name = "store_and_reload_sve_predicate_nxv8i1"}> ({
  ^bb0(%arg0: vector<[8]xi1>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<[8]xi1>>
    "memref.store"(%arg0, %0) : (vector<[8]xi1>, memref<vector<[8]xi1>>) -> ()
    %1 = "memref.load"(%0) : (memref<vector<[8]xi1>>) -> vector<[8]xi1>
    "func.return"(%1) : (vector<[8]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi1>) -> vector<[16]xi1>, sym_name = "store_and_reload_sve_predicate_nxv16i1"}> ({
  ^bb0(%arg0: vector<[16]xi1>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<[16]xi1>>
    "memref.store"(%arg0, %0) : (vector<[16]xi1>, memref<vector<[16]xi1>>) -> ()
    %1 = "memref.load"(%0) : (memref<vector<[16]xi1>>) -> vector<[16]xi1>
    "func.return"(%1) : (vector<[16]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<[7]xi1>) -> vector<[7]xi1>, sym_name = "store_and_reload_unsupported_type"}> ({
  ^bb0(%arg0: vector<[7]xi1>):
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<[7]xi1>>
    "memref.store"(%arg0, %0) : (vector<[7]xi1>, memref<vector<[7]xi1>>) -> ()
    %1 = "memref.load"(%0) : (memref<vector<[7]xi1>>) -> vector<[7]xi1>
    "func.return"(%1) : (vector<[7]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<3x[8]xi1>) -> vector<[8]xi1>, sym_name = "store_2d_mask_and_reload_slice"}> ({
  ^bb0(%arg0: vector<3x[8]xi1>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<vector<3x[8]xi1>>
    "memref.store"(%arg0, %1) : (vector<3x[8]xi1>, memref<vector<3x[8]xi1>>) -> ()
    %2 = "vector.type_cast"(%1) : (memref<vector<3x[8]xi1>>) -> memref<3xvector<[8]xi1>>
    %3 = "memref.load"(%2, %0) : (memref<3xvector<[8]xi1>>, index) -> vector<[8]xi1>
    "func.return"(%3) : (vector<[8]xi1>) -> ()
  }) : () -> ()
}) : () -> ()
