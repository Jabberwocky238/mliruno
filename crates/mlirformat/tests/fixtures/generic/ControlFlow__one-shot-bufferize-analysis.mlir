"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>) -> tensor<5xf32>, sym_name = "single_branch"}> ({
  ^bb0(%arg0: tensor<5xf32>):
    "cf.br"(%arg0)[^bb1] : (tensor<5xf32>) -> ()
  ^bb1(%0: tensor<5xf32>):  // pred: ^bb0
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1, tensor<5xf32>, tensor<5xf32>) -> tensor<5xf32>, sym_name = "diamond_branch"}> ({
  ^bb0(%arg0: i1, %arg1: tensor<5xf32>, %arg2: tensor<5xf32>):
    "cf.cond_br"(%arg0, %arg1, %arg2)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (i1, tensor<5xf32>, tensor<5xf32>) -> ()
  ^bb1(%0: tensor<5xf32>):  // 2 preds: ^bb2, ^bb3
    "func.return"(%0) : (tensor<5xf32>) -> ()
  ^bb2(%1: tensor<5xf32>):  // pred: ^bb0
    "cf.br"(%1)[^bb1] : (tensor<5xf32>) -> ()
  ^bb3(%2: tensor<5xf32>):  // pred: ^bb0
    "cf.br"(%2)[^bb1] : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()
