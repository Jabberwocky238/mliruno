use super::*;

use mlircontext::Attr;

/// Represents a C++ class definition, encapsulating fields and methods.
#[mlir::op(
    "emitc.class",
    format = "($class_type^)? (`final` $final_specifier^)? $sym_name attr-dict-with-keyword $body",
    traits(AutomaticAllocationScope, HasOnlyGraphRegion, IsIsolatedFromAbove, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct ClassOp {
    #[attr(symbol)]
    pub sym_name: Attr,
    pub final_specifier: bool,
    #[attr(default = "0")]
    pub class_type: Option<ClassType>,
    pub body: RegionId,
}
