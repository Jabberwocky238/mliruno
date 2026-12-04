use super::*;

#[mlir::op(
    "builtin.unrealized_conversion_cast",
    format = "($inputs^ `:` type($inputs))? `to` type($outputs) attr-dict",
    results(outputs),
    types(
        "inputs" = Tp::Not(&Tp::Token),
        "outputs" = Tp::Not(&Tp::Token)
    )
)]
pub struct UnrealizedConversionCast<'a> {
    #[slot(input_types)]
    pub inputs: Vec<ValueId>,
    pub input_types: Vec<Type<'a>>,
    pub outputs: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unrealized_conversion_cast_upstream {
            input: r#"func.func @emptyCast() -> index {
    %0 = builtin.unrealized_conversion_cast to index
    return %0 : index
}
"#,
            custom: r#"module {
  func.func @emptyCast() -> index {
    %0 = builtin.unrealized_conversion_cast to index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "emptyCast"}> ({
    %0 = "builtin.unrealized_conversion_cast"() : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
