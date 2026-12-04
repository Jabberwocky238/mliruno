#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global_load`: Direct load of a mutable value from a global
///
/// Performs a non-atomic, non-volatile, non-synchronized load from a global
/// that may be mutable.
///
/// It is fully expected that these constraints are not suitable for
/// all situations, and alternative ops should be defined and used for more
/// advanced cases.
///
/// This op is side effecting and may not be valid to use in graph regions
/// without additional consideration to evaluation order constraints. See
/// `global_load_graph` for op which allows for explicit ordering constraints.
///
/// Example:
///
/// ```mlir
/// %0 = ml_program.global_load @foobar : tensor<?xi32>
/// ```
#[mlir::op("ml_program.global_load", format = "$global `:` type($result) attr-dict", results(result), effects(read(operand = 0)), ods("global" = C::SymbolRef))]
pub struct GlobalLoadOp<'a> {
    pub global: Attribute<'a>,
    pub result: Type<'a>,
}
