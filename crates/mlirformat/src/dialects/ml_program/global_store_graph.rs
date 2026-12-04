#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global_store_graph`: Direct store of a value into a mutable global
///
/// Performs a non-atomic, non-volatile, non-synchronized store to a mutable
/// global.
///
/// It is fully expected that these constraints are not suitable for
/// all situations, and alternative ops should be defined and used for more
/// advanced cases.
///
/// This op is side effecting and may not be valid to use in graph regions
/// without additional consideration to evaluation order constraints.
///
/// Example:
///
/// ```mlir
/// %token = ml_program.global_store @foobar = %0 : tensor<?xi32>
///   ordering (%in_token -> !ml_program.token) : tensor<?xi32>
/// ```
#[mlir::op(
    "ml_program.global_store_graph",
    format = "$global `=` $value `` custom<TokenOrdering>($consumeTokens, type($produceToken)) `:` type($value) attr-dict",
    results(produce_token),
    effects(read(operand = 0)),
    ods("global" = C::SymbolRef),
    types(
        "value" = Tp::Not(&Tp::Token),
        "consumeTokens" = Tp::Dialect("ml_program.token"),
        "produceToken" = Tp::Dialect("ml_program.token")
    )
)]
pub struct GlobalStoreGraphOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(consume_tokens_ty, name = "consumeTokens")]
    pub consume_tokens: Vec<ValueId>,
    pub global: Attribute<'a>,
    pub value_ty: Type<'a>,
    #[dtype(is = "!ml_program.token")]
    pub consume_tokens_ty: Type<'a>,
    #[dtype(name = "produceToken", is = "!ml_program.token")]
    pub produce_token: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_store_graph_upstream {
            input: r#"ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
ml_program.subgraph @global_load_store_tokens() -> (tensor<?xi32>, !ml_program.token) {
  %token1 = ml_program.token
  %0, %token2 = ml_program.global_load_graph @global_mutable_undef
      ordering(() -> !ml_program.token) : tensor<?xi32>
  %token3 = ml_program.global_store_graph @global_mutable_undef = %0
      ordering(%token1, %token2 -> !ml_program.token) : tensor<?xi32>
  %token4 = ml_program.global_store_graph @global_mutable_undef = %0
      ordering(%token3 -> !ml_program.token) : tensor<?xi32>

  ml_program.output %0, %token3 : tensor<?xi32>, !ml_program.token
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
  ml_program.subgraph @global_load_store_tokens() -> (tensor<?xi32>, !ml_program.token) {
    %0 = ml_program.token
    %result, %produceToken = ml_program.global_load_graph @global_mutable_undef ordering(() -> !ml_program.token) : tensor<?xi32>
    %1 = ml_program.global_store_graph @global_mutable_undef = %result ordering(%0, %produceToken -> !ml_program.token) : tensor<?xi32>
    %2 = ml_program.global_store_graph @global_mutable_undef = %result ordering(%1 -> !ml_program.token) : tensor<?xi32>
    ml_program.output %result, %1 : tensor<?xi32>, !ml_program.token
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %0 = "ml_program.token"() : () -> !ml_program.token
    %1:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %2 = "ml_program.global_store_graph"(%1#0, %0, %1#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %3 = "ml_program.global_store_graph"(%1#0, %2) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%1#0, %2) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_store_graph_cover_0 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %0 = "ml_program.token"() : () -> !ml_program.token
    %1:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %2 = "ml_program.global_store_graph"(%1#0) <{global = @global_mutable_undef}> : (tensor<?xi32>) -> !ml_program.token
    %3 = "ml_program.global_store_graph"(%1#0, %2) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%1#0, %2) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
  ml_program.subgraph @global_load_store_tokens() -> (tensor<?xi32>, !ml_program.token) {
    %0 = ml_program.token
    %result, %produceToken = ml_program.global_load_graph @global_mutable_undef ordering(() -> !ml_program.token) : tensor<?xi32>
    %1 = ml_program.global_store_graph @global_mutable_undef = %result ordering(() -> !ml_program.token) : tensor<?xi32>
    %2 = ml_program.global_store_graph @global_mutable_undef = %result ordering(%1 -> !ml_program.token) : tensor<?xi32>
    ml_program.output %result, %1 : tensor<?xi32>, !ml_program.token
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %0 = "ml_program.token"() : () -> !ml_program.token
    %1:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %2 = "ml_program.global_store_graph"(%1#0) <{global = @global_mutable_undef}> : (tensor<?xi32>) -> !ml_program.token
    %3 = "ml_program.global_store_graph"(%1#0, %2) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%1#0, %2) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
