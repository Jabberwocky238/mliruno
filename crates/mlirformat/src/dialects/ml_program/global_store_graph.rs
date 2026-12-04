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
#[mlir::op("ml_program.global_store_graph", format = "$global `=` $value `` custom<TokenOrdering>($consumeTokens, type($produceToken)) `:` type($value) attr-dict", results(produce_token), effects(read(operand = 0)), ods("global" = C::SymbolRef))]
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
