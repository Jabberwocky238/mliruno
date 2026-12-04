use super::*;

#[mlir::op(
    "ub.poison",
    format = "attr-dict (`<` $value^ `>`)? `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    types("result" = Tp::Not(&Tp::Token))
)]
pub struct PoisonOp<'a> {
    #[attr(dialect = "ub.poison", default = "")]
    pub value: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept poison_accept_0 {
            input: r#"func.func @ub() -> index {
  %0 = ub.poison : index
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @ub() -> index {
    %0 = ub.poison : index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "ub"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept poison_accept_1 {
            input: r#"func.func @merge_poison() -> (i32, i32) {
  %0 = ub.poison : i32
  %1 = ub.poison : i32
  return %0, %1 : i32, i32
}
"#,
            custom: r#"module {
  func.func @merge_poison() -> (i32, i32) {
    %0 = ub.poison : i32
    %1 = ub.poison : i32
    return %0, %1 : i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i32, i32), sym_name = "merge_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %1 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    "func.return"(%0, %1) : (i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept poison_accept_2 {
            input: r#"func.func @bitcastPoisonItoFP() -> f32 {
  %p = ub.poison : i32
  %res = arith.bitcast %p : i32 to f32
  return %res : f32
}
"#,
            custom: r#"module {
  func.func @bitcastPoisonItoFP() -> f32 {
    %0 = ub.poison : i32
    %1 = arith.bitcast %0 : i32 to f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "bitcastPoisonItoFP"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %1 = "arith.bitcast"(%0) : (i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
