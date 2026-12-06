"builtin.module"() ({
  "func.func"() <{function_type = (tensor<i32>, i1, i32) -> tensor<i32>, sym_name = "write_to_alloc_tensor_or_readonly_tensor"}> ({
  ^bb0(%arg0: tensor<i32>, %arg1: i1, %arg2: i32):
    %0 = "scf.if"(%arg1) ({
      "scf.yield"(%arg0) : (tensor<i32>) -> ()
    }, {
      %1 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<i32>
      %2 = "tensor.insert"(%arg2, %1) : (i32, tensor<i32>) -> tensor<i32>
      "scf.yield"(%2) : (tensor<i32>) -> ()
    }) : (i1) -> tensor<i32>
    "func.return"(%0) : (tensor<i32>) -> ()
  }) : () -> ()
}) : () -> ()
