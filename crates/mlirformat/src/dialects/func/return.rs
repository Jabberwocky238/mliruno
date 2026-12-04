use super::*;

#[mlir::op(
    "func.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [FuncOp],
        IsTerminator,
        MemRefsNormalizable,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct Return<'a> {
    #[slot(types)]
    pub operands: Vec<ValueId>,
    pub types: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept return_accept_0 {
            input: r#"func.func @main(%arg0: i8) {
  %0 = math.ctlz %arg0 : i8
  func.return
}
"#,
            custom: r#"module {
  func.func @main(%arg0: i8) {
    %0 = math.ctlz %arg0 : i8
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (), sym_name = "main"}> ({
  ^bb0(%arg0: i8):
    %0 = "math.ctlz"(%arg0) : (i8) -> i8
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_1 {
            input: r#"func.func @main(%arg0: i32) {
  %0 = math.ctlz %arg0 : i32
  func.return
}
"#,
            custom: r#"module {
  func.func @main(%arg0: i32) {
    %0 = math.ctlz %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "main"}> ({
  ^bb0(%arg0: i32):
    %0 = "math.ctlz"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_2 {
            input: r#"func.func @cttz(%arg0 : i32) {
  %0 = math.cttz %arg0 : i32
  func.return
}
"#,
            custom: r#"module {
  func.func @cttz(%arg0: i32) {
    %0 = math.cttz %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "cttz"}> ({
  ^bb0(%arg0: i32):
    %0 = "math.cttz"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify return_reject_verify_3 {
            input: r#"func.func @test_cond_if_wrong_terminator_op(%arg0: tensor<i1>) -> tensor<i32> {
  %0 = "tosa.cond_if"(%arg0) ({
    %1 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
    "tosa.yield"(%1) : (tensor<i32>) -> ()
  }, {
    %2 = "tosa.const"() <{values = dense<2> : tensor<i32>}> : () -> tensor<i32>
    "func.return"(%2) : (tensor<i32>) -> ()
  }) : (tensor<i1>) -> tensor<i32>
  return %0 : tensor<i32>
}
"#,
            error: r#"'func.return' op expects parent op 'func.func'"#,
        }
        reject_verify return_reject_verify_4 {
            input: r#"func.func @test_while_loop_wrong_terminator(%arg0: tensor<i32>, %arg1: tensor<i32>) -> tensor<i32> {
    %0 = tosa.while_loop (%arg2 = %arg0) : (tensor<i32>) -> tensor<i32> {
      %1 = tosa.greater_equal %arg1, %arg2 : (tensor<i32>, tensor<i32>) -> tensor<i1>
      "func.return"(%arg2) : (tensor<i32>) -> ()
    } do {
    ^bb0(%arg2: tensor<i32>):
      %1 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %2 = tosa.add %arg2, %1 : (tensor<i32>, tensor<i32>) -> tensor<i32>
      tosa.yield %2 : tensor<i32>
    }
    return %0 : tensor<i32>
}
"#,
            error: r#"'func.return' op expects parent op 'func.func'"#,
        }
        accept return_cover_0 {
            input: r#"func.func @return_op(%a : i32) -> i32 {
  "func.return" (%a) : (i32)->()
}
"#,
            custom: r#"module {
  func.func @return_op(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "return_op"}> ({
  ^bb0(%arg0: i32):
    "func.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
