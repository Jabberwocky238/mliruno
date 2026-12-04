#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global_load_graph`: Direct load of a mutable value from a global in Graph region
///
/// Performs a non-atomic, non-volatile, non-synchronized load from a global
/// that may be mutable.
///
/// It is fully expected that these constraints are not suitable for all
/// situations, and alternative ops should be defined and used for more advanced
/// cases.
///
/// This op is side effecting and may not be valid to use in graph regions
/// without additional consideration to evaluation order constraints.
///
/// Example:
///
/// ```mlir
/// %0, %cstr = ml_program.global_load_graph @foobar
///   ordering (%token -> !ml_program.token) : tensor<?xi32>
/// ```
#[mlir::op(
    "ml_program.global_load_graph",
    format = "$global `` custom<TokenOrdering>($consumeTokens, type($produceToken)) `:` type($result) attr-dict",
    results(
        result,
        produce_token
    ),
    effects(read(operand = 0)),
    ods("global" = C::SymbolRef),
    types(
        "consumeTokens" = Tp::Dialect("ml_program.token"),
        "result" = Tp::Not(&Tp::Token),
        "produceToken" = Tp::Dialect("ml_program.token")
    )
)]
pub struct GlobalLoadGraphOp<'a> {
    #[slot(consume_tokens_ty, name = "consumeTokens")]
    pub consume_tokens: Vec<ValueId>,
    pub global: Attribute<'a>,
    #[dtype(is = "!ml_program.token")]
    pub consume_tokens_ty: Type<'a>,
    pub result: Type<'a>,
    #[dtype(name = "produceToken", is = "!ml_program.token")]
    pub produce_token: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_load_graph_upstream {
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
        accept global_load_graph_variant6_hand_cover_0 {
            input: r#"ml_program.global private mutable @g : tensor<?xi32>
ml_program.subgraph @f(%t: !ml_program.token) -> (tensor<?xi32>, !ml_program.token) {
  %0, %t2 = ml_program.global_load_graph @g ordering(%t -> !ml_program.token) : tensor<?xi32>
  ml_program.output %0, %t2 : tensor<?xi32>, !ml_program.token
}
"#,
            custom: r#"module {
  ml_program.global private mutable @g : tensor<?xi32>
  ml_program.subgraph @f(%arg0: !ml_program.token) -> (tensor<?xi32>, !ml_program.token) {
    %result, %produceToken = ml_program.global_load_graph @g ordering(%arg0 -> !ml_program.token) : tensor<?xi32>
    ml_program.output %result, %produceToken : tensor<?xi32>, !ml_program.token
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "g", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = (!ml_program.token) -> (tensor<?xi32>, !ml_program.token), sym_name = "f"}> ({
  ^bb0(%arg0: !ml_program.token):
    %0:2 = "ml_program.global_load_graph"(%arg0) <{global = @g}> : (!ml_program.token) -> (tensor<?xi32>, !ml_program.token)
    "ml_program.output"(%0#0, %0#1) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
