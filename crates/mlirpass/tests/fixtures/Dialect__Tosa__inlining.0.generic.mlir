"builtin.module"() ({
  "builtin.module"() ({
    "func.func"() <{function_type = (tensor<f32>, tensor<f32>, tensor<i1>) -> tensor<f32>, sym_name = "inlined_if_fn"}> ({
    ^bb0(%arg12: tensor<f32>, %arg13: tensor<f32>, %arg14: tensor<i1>):
      %7 = "tosa.cond_if"(%arg14, %arg12, %arg13) ({
      ^bb0(%arg17: tensor<f32>, %arg18: tensor<f32>):
        %9 = "tosa.add"(%arg17, %arg18) : (tensor<f32>, tensor<f32>) -> tensor<f32>
        "tosa.yield"(%9) : (tensor<f32>) -> ()
      }, {
      ^bb0(%arg15: tensor<f32>, %arg16: tensor<f32>):
        %8 = "tosa.sub"(%arg15, %arg16) : (tensor<f32>, tensor<f32>) -> tensor<f32>
        "tosa.yield"(%8) : (tensor<f32>) -> ()
      }) : (tensor<i1>, tensor<f32>, tensor<f32>) -> tensor<f32>
      "func.return"(%7) : (tensor<f32>) -> ()
    }) : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>) -> tensor<10xi32>, sym_name = "inlined_while_fn"}> ({
    ^bb0(%arg0: tensor<i32>, %arg1: tensor<i32>, %arg2: tensor<i32>, %arg3: tensor<10xi32>):
      %0 = "tosa.const_shape"() <{values = dense<1> : tensor<1xindex>}> : () -> !tosa.shape<1>
      %1:4 = "tosa.while_loop"(%arg0, %arg1, %arg2, %arg3) ({
      ^bb0(%arg8: tensor<i32>, %arg9: tensor<i32>, %arg10: tensor<i32>, %arg11: tensor<10xi32>):
        %5 = "tosa.greater_equal"(%arg8, %arg9) : (tensor<i32>, tensor<i32>) -> tensor<i1>
        %6 = "tosa.logical_not"(%5) : (tensor<i1>) -> tensor<i1>
        "tosa.yield"(%6) : (tensor<i1>) -> ()
      }, {
      ^bb0(%arg4: tensor<i32>, %arg5: tensor<i32>, %arg6: tensor<i32>, %arg7: tensor<10xi32>):
        %2 = "tosa.add"(%arg4, %arg5) : (tensor<i32>, tensor<i32>) -> tensor<i32>
        %3 = "tosa.reshape"(%2, %0) : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
        %4 = "tosa.add"(%arg7, %3) : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
        "tosa.yield"(%2, %arg5, %arg6, %4) : (tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>) -> ()
      }) : (tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>)
      "func.return"(%1#3) : (tensor<10xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

