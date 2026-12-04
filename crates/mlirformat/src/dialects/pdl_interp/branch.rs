#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.branch`: General branch operation
///
/// `pdl_interp.branch` operations expose general branch functionality to the
/// interpreter, and are generally used to branch from one pattern match
/// sequence to another.
///
/// Example:
///
/// ```mlir
/// pdl_interp.branch ^dest
/// ```
#[mlir::op("pdl_interp.branch", format = "$dest attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct BranchOp<'a> {
    #[successor]
    pub dest: BlockId,
}
