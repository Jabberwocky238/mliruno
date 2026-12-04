use super::*;

#[mlir::op(
    "cf.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    types("destOperands" = Tp::Not(&Tp::Token))
)]
pub struct Br<'a> {
    #[successor]
    pub dest: BlockId,
    #[slot(dest_types, name = "destOperands")]
    pub dest_operands: Vec<ValueId>,
    pub dest_types: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept br_accept_0 {
            input: r#"func.func @no_loop() {
  cf.br ^bb1
^bb1:
  return
}
"#,
            custom: r#"module {
  func.func @no_loop() {
    cf.br ^bb1
  ^bb1:  // pred: ^bb0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_loop"}> ({
    "cf.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept br_accept_1 {
            input: r#"func.func @unreachable_block() {
  return
^bb1(%arg0: index):
  cf.br ^bb1(%arg0 : index)
}
"#,
            custom: r#"module {
  func.func @unreachable_block() {
    return
  ^bb1(%0: index):  // pred: ^bb1
    cf.br ^bb1(%0 : index)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unreachable_block"}> ({
    "func.return"() : () -> ()
  ^bb1(%0: index):  // pred: ^bb1
    "cf.br"(%0)[^bb1] : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept br_accept_2 {
            input: r#"func.func @f(%arg0: f32) {
  cf.br ^loop(%arg0: f32)
^loop(%loop: f32):
  cf.br ^loop(%loop: f32)
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    cf.br ^bb1(%arg0 : f32)
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    cf.br ^bb1(%0 : f32)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    "cf.br"(%arg0)[^bb1] : (f32) -> ()
  ^bb1(%0: f32):  // 2 preds: ^bb0, ^bb1
    "cf.br"(%0)[^bb1] : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
