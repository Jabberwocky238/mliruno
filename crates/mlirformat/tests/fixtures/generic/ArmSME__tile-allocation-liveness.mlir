"builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xf32>) -> (), sym_name = "cond_branch_with_backedge"}> ({
  ^bb0(%arg0: vector<[4]xf32>):
    %0 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    %1 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    %2 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    %3 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1 : index}> : () -> index
    %6 = "arith.constant"() <{value = 10 : index}> : () -> index
    "cf.br"(%4, %0)[^bb1] : (index, vector<[4]x[4]xf32>) -> ()
  ^bb1(%7: index, %8: vector<[4]x[4]xf32>):  // 2 preds: ^bb0, ^bb2
    %9 = "arith.cmpi"(%7, %6) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%9, %8, %1, %2, %3)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 4>}> : (i1, vector<[4]x[4]xf32>, vector<[4]x[4]xf32>, vector<[4]x[4]xf32>, vector<[4]x[4]xf32>) -> ()
  ^bb2:  // pred: ^bb1
    %10 = "arm_sme.insert_tile_slice"(%arg0, %8, %7) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]xf32>, vector<[4]x[4]xf32>, index) -> vector<[4]x[4]xf32>
    %11 = "arith.addi"(%7, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%11, %10)[^bb1] : (index, vector<[4]x[4]xf32>) -> ()
  ^bb3(%12: vector<[4]x[4]xf32>, %13: vector<[4]x[4]xf32>, %14: vector<[4]x[4]xf32>, %15: vector<[4]x[4]xf32>):  // pred: ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
