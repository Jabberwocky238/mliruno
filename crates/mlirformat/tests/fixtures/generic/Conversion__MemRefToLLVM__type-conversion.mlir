"builtin.module"() ({
  "func.func"() <{function_type = (i64) -> i64, sym_name = "simple_func_conversion"}> ({
  ^bb0(%arg0: i64):
    "func.return"(%arg0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i17) -> i17, sym_name = "one_to_n_return_conversion"}> ({
  ^bb0(%arg1: i17):
    "func.return"(%arg1) : (i17) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i17) -> i17, sym_name = "caller"}> ({
  ^bb0(%arg0: i17):
    %0 = "func.call"(%arg0) <{callee = @one_to_n_return_conversion}> : (i17) -> i17
    "func.return"(%0) : (i17) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i17, i1) -> (i17, i1), sym_name = "multi_return"}> ({
  ^bb0(%arg2: i17, %arg3: i1):
    "func.return"(%arg2, %arg3) : (i17, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i17) -> (i17, i1, i17), sym_name = "caller"}> ({
  ^bb0(%arg0: i1, %arg1: i17):
    %0:2 = "func.call"(%arg1, %arg0) <{callee = @multi_return}> : (i17, i1) -> (i17, i1)
    "func.return"(%0#0, %0#1, %0#0) : (i17, i1, i17) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1, i17) -> (), sym_name = "branch"}> ({
  ^bb0(%arg0: i1, %arg1: i17):
    "cf.br"(%arg1, %arg0)[^bb1] : (i17, i1) -> ()
  ^bb1(%0: i17, %1: i1):  // 2 preds: ^bb0, ^bb1
    "cf.cond_br"(%1, %arg1, %1, %0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 2, 1>}> : (i1, i17, i1, i17) -> ()
  ^bb2(%2: i17):  // pred: ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
