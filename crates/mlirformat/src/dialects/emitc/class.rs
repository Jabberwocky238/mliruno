use super::*;

use crate::SymbolName;

/// Represents a C++ class definition, encapsulating fields and methods.
#[mlir::op(
    "emitc.class",
    format = "($class_type^)? (`final` $final_specifier^)? $sym_name attr-dict-with-keyword $body",
    traits(AutomaticAllocationScope, HasOnlyGraphRegion, IsIsolatedFromAbove, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct ClassOp {
    pub sym_name: SymbolName,
    pub final_specifier: bool,
    #[attr(default = "0")]
    pub class_type: Option<ClassType>,
    pub body: RegionId,
}
