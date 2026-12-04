#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to sink vector producer operations forward in a block to
/// place them immediately before their first use.
#[mlir::op(
    "transform.apply_patterns.x86.sink_vector_producer_ops",
    format = "attr-dict"
)]
pub struct ApplySinkVectorProducerOpsPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_x86_sink_vector_producer_ops_accept_0 {
            input: r#"func.func @negative_no_infinite_looping(%arg0: memref<16x16xf32>, %arg1: vector<8xf32>) -> vector<8xf32> {
  %c0 = arith.constant 0 : index
  %c8 = arith.constant 8 : index
  %0 = vector.load %arg0[%c0, %c0] : memref<16x16xf32>, vector<8xf32>
  %1 = vector.load %arg0[%c0, %c8] : memref<16x16xf32>, vector<8xf32>
  %2 = vector.fma %0, %1, %arg1 : vector<8xf32>
  return %2: vector<8xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.sink_vector_producer_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @negative_no_infinite_looping(%arg0: memref<16x16xf32>, %arg1: vector<8xf32>) -> vector<8xf32> {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %0 = vector.load %arg0[%c0, %c0] : memref<16x16xf32>, vector<8xf32>
    %1 = vector.load %arg0[%c0, %c8] : memref<16x16xf32>, vector<8xf32>
    %2 = vector.fma %0, %1, %arg1 : vector<8xf32>
    return %2 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.sink_vector_producer_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x16xf32>, vector<8xf32>) -> vector<8xf32>, sym_name = "negative_no_infinite_looping"}> ({
  ^bb0(%arg1: memref<16x16xf32>, %arg2: vector<8xf32>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "vector.load"(%arg1, %1, %1) : (memref<16x16xf32>, index, index) -> vector<8xf32>
    %4 = "vector.load"(%arg1, %1, %2) : (memref<16x16xf32>, index, index) -> vector<8xf32>
    %5 = "vector.fma"(%3, %4, %arg2) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%5) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.sink_vector_producer_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_x86_sink_vector_producer_ops_accept_1 {
            input: r#"func.func @negative_no_sink_outside_block(%arg0: memref<8x16xf32>, %arg1: i1) -> vector<8xf32> {
  %c0 = arith.constant 0 : index
  %c8 = arith.constant 8 : index
  %0 = vector.load %arg0[%c0, %c0] : memref<8x16xf32>, vector<8xf32>
  %1 = vector.load %arg0[%c0, %c8] : memref<8x16xf32>, vector<8xf32>
  %2 = scf.if %arg1 -> (vector<8xf32>) {
    scf.yield %0 : vector<8xf32>
  } else {
    scf.yield %1 : vector<8xf32>
  }
  return %2 : vector<8xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.sink_vector_producer_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @negative_no_sink_outside_block(%arg0: memref<8x16xf32>, %arg1: i1) -> vector<8xf32> {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %0 = vector.load %arg0[%c0, %c0] : memref<8x16xf32>, vector<8xf32>
    %1 = vector.load %arg0[%c0, %c8] : memref<8x16xf32>, vector<8xf32>
    %2 = scf.if %arg1 -> (vector<8xf32>) {
      scf.yield %0 : vector<8xf32>
    } else {
      scf.yield %1 : vector<8xf32>
    }
    return %2 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.sink_vector_producer_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x16xf32>, i1) -> vector<8xf32>, sym_name = "negative_no_sink_outside_block"}> ({
  ^bb0(%arg1: memref<8x16xf32>, %arg2: i1):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "vector.load"(%arg1, %1, %1) : (memref<8x16xf32>, index, index) -> vector<8xf32>
    %4 = "vector.load"(%arg1, %1, %2) : (memref<8x16xf32>, index, index) -> vector<8xf32>
    %5 = "scf.if"(%arg2) ({
      "scf.yield"(%3) : (vector<8xf32>) -> ()
    }, {
      "scf.yield"(%4) : (vector<8xf32>) -> ()
    }) : (i1) -> vector<8xf32>
    "func.return"(%5) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.sink_vector_producer_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_x86_sink_vector_producer_ops_accept_2 {
            input: r#"func.func @sink_vector_loads(%arg0: memref<16x16xf32>, %arg1: vector<8xf32>) -> vector<8xf32> {
  %c0 = arith.constant 0 : index
  %c8 = arith.constant 8 : index
  %0 = vector.load %arg0[%c0, %c0] : memref<16x16xf32>, vector<8xf32>
  %1 = vector.load %arg0[%c0, %c8] : memref<16x16xf32>, vector<8xf32>
  %2 = vector.load %arg0[%c8, %c0] : memref<16x16xf32>, vector<8xf32>
  %3 = vector.load %arg0[%c8, %c8] : memref<16x16xf32>, vector<8xf32>
  %4 = vector.fma %0, %1, %arg1 : vector<8xf32>
  %5 = vector.fma %2, %3, %4 : vector<8xf32>
  return %5 : vector<8xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.sink_vector_producer_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @sink_vector_loads(%arg0: memref<16x16xf32>, %arg1: vector<8xf32>) -> vector<8xf32> {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %0 = vector.load %arg0[%c0, %c0] : memref<16x16xf32>, vector<8xf32>
    %1 = vector.load %arg0[%c0, %c8] : memref<16x16xf32>, vector<8xf32>
    %2 = vector.load %arg0[%c8, %c0] : memref<16x16xf32>, vector<8xf32>
    %3 = vector.load %arg0[%c8, %c8] : memref<16x16xf32>, vector<8xf32>
    %4 = vector.fma %0, %1, %arg1 : vector<8xf32>
    %5 = vector.fma %2, %3, %4 : vector<8xf32>
    return %5 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.sink_vector_producer_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x16xf32>, vector<8xf32>) -> vector<8xf32>, sym_name = "sink_vector_loads"}> ({
  ^bb0(%arg1: memref<16x16xf32>, %arg2: vector<8xf32>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "vector.load"(%arg1, %1, %1) : (memref<16x16xf32>, index, index) -> vector<8xf32>
    %4 = "vector.load"(%arg1, %1, %2) : (memref<16x16xf32>, index, index) -> vector<8xf32>
    %5 = "vector.load"(%arg1, %2, %1) : (memref<16x16xf32>, index, index) -> vector<8xf32>
    %6 = "vector.load"(%arg1, %2, %2) : (memref<16x16xf32>, index, index) -> vector<8xf32>
    %7 = "vector.fma"(%3, %4, %arg2) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %8 = "vector.fma"(%5, %6, %7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%8) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.sink_vector_producer_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
