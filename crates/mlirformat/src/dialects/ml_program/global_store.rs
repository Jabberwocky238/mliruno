#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global_store`: Direct store of a value into a mutable global
///
/// Performs a non-atomic, non-volatile, non-synchronized store to a mutable
/// global.
///
/// It is fully expected that these constraints are not suitable for
/// all situations, and alternative ops should be defined and used for more
/// advanced cases.
///
/// This op is side effecting and may not be valid to use in graph regions
/// without additional consideration to evaluation order constraints. See
/// `global_store_graph` for op which allows for explicit ordering constraints.
///
/// Example:
///
/// ```mlir
/// ml_program.global_store @foobar = %0 : tensor<?xi32>
/// ```
#[mlir::op("ml_program.global_store", format = "$global `=` $value `:` type($value) attr-dict", effects(write(operand = 0)), ods("global" = C::SymbolRef))]
pub struct GlobalStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub global: Attribute<'a>,
    pub value_ty: Type<'a>,
}
