module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.sequence %arg0 : !transform.any_op -> !transform.any_op failures(suppress) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.structured.match ops{["arith.muli"]} in %arg1 : (!transform.any_op) -> !transform.any_op
      %2:3 = split_handle %1 : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      yield %2#0 : !transform.any_op
    }
    transform.yield 
  }
}

// -----
module {
  func.func @test_licm(%arg0: index, %arg1: index, %arg2: index) {
    scf.for %arg3 = %arg0 to %arg1 step %arg2 {
      %0 = arith.muli %arg0, %arg1 : index
      vector.print %0 : index
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_licm to %0 : !transform.any_op
      transform.yield 
    }
  }
}

// -----
module {
  func.func @verify_success(%arg0: f64) -> f64 {
    return %arg0 : f64
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.verify %0 : !transform.any_op
      transform.yield 
    }
  }
}

// -----
module {
  func.func @no_constant_under_loop(%arg0: index, %arg1: index, %arg2: index) {
    scf.for %arg3 = %arg0 to %arg1 step %arg2 {
      %c0 = arith.constant 0 : index
    }
    return
  }
  module @named_inclusion attributes {transform.with_named_sequence} {
    transform.named_sequence @print(%arg0: !transform.any_op {transform.readonly}) {
      transform.debug.emit_remark_at %arg0, "matched func" : !transform.any_op
      transform.yield 
    }
    transform.named_sequence @match_constant_not_under_scf_for(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
      transform.match.operation_name %arg0 ["arith.constant"] : !transform.any_op
      %0 = transform.get_parent_op %arg0 {allow_empty_results, op_name = "scf.for"} : (!transform.any_op) -> !transform.any_op
      transform.match.operation_empty %0 : !transform.any_op
      transform.yield %arg0 : !transform.any_op
    }
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %updated_root = transform.foreach_match in %arg0 
          @match_constant_not_under_scf_for -> @print : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

