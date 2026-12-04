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
#[mlir::op("ml_program.global_load_graph", format = "$global `` custom<TokenOrdering>($consumeTokens, type($produceToken)) `:` type($result) attr-dict", results(result, produce_token), effects(read(operand = 0)), ods("global" = C::SymbolRef))]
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
