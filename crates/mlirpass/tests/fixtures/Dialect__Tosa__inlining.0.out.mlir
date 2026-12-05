module {
  module {
    func.func @inlined_if_fn(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
      %0 = tosa.cond_if %arg2 (%arg3 = %arg0, %arg4 = %arg1) : tensor<i1> (tensor<f32>, tensor<f32>) -> tensor<f32> {
      ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
        %1 = tosa.add %arg3, %arg4 : (tensor<f32>, tensor<f32>) -> tensor<f32>
        tosa.yield %1 : tensor<f32>
      } else {
      ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
        %1 = tosa.sub %arg3, %arg4 : (tensor<f32>, tensor<f32>) -> tensor<f32>
        tosa.yield %1 : tensor<f32>
      }
      return %0 : tensor<f32>
    }
  }
  module {
    func.func @inlined_while_fn(%arg0: tensor<i32>, %arg1: tensor<i32>, %arg2: tensor<i32>, %arg3: tensor<10xi32>) -> tensor<10xi32> {
      %0 = tosa.const_shape  {values = dense<1> : tensor<1xindex>} : () -> !tosa.shape<1>
      %1:4 = tosa.while_loop (%arg4 = %arg0, %arg5 = %arg1, %arg6 = %arg2, %arg7 = %arg3) : (tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>) {
        %2 = tosa.greater_equal %arg4, %arg5 : (tensor<i32>, tensor<i32>) -> tensor<i1>
        %3 = tosa.logical_not %2 : (tensor<i1>) -> tensor<i1>
        tosa.yield %3 : tensor<i1>
      } do {
      ^bb0(%arg4: tensor<i32>, %arg5: tensor<i32>, %arg6: tensor<i32>, %arg7: tensor<10xi32>):
        %2 = tosa.add %arg4, %arg5 : (tensor<i32>, tensor<i32>) -> tensor<i32>
        %3 = tosa.reshape %2, %0 : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
        %4 = tosa.add %arg7, %3 : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
        tosa.yield %2, %arg5, %arg6, %4 : tensor<i32>, tensor<i32>, tensor<i32>, tensor<10xi32>
      }
      return %1#3 : tensor<10xi32>
    }
  }
}

