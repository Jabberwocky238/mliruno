module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
      transform.apply_patterns to %0 {
        transform.apply_patterns.tensor.fold_tensor_empty {fold_single_use_only = true}
      } : !transform.op<"func.func">
      transform.yield 
    }
  }
  func.func @double_use_of_tensor_empty(%arg0: index, %arg1: index) -> (tensor<5x?x20xf32>, tensor<5x?x20xf32>) {
    %0 = tensor.empty(%arg0) : tensor<?x10x40xf32>
    %extracted_slice = tensor.extract_slice %0[0, 0, 0] [5, %arg1, 20] [1, 1, 1] : tensor<?x10x40xf32> to tensor<5x?x20xf32>
    %extracted_slice_0 = tensor.extract_slice %0[1, 1, 1] [5, %arg1, 20] [1, 1, 1] : tensor<?x10x40xf32> to tensor<5x?x20xf32>
    return %extracted_slice, %extracted_slice_0 : tensor<5x?x20xf32>, tensor<5x?x20xf32>
  }
}

