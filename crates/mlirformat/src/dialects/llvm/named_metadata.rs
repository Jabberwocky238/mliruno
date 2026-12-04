#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.named_metadata`: Module-level named metadata
///
/// Represents an LLVM named metadata node (`llvm::NamedMDNode`). Named
/// metadata nodes are module-level metadata that associate a name string
/// with a list of metadata nodes. Each operand must be an `#llvm.md_node`.
///
/// Note: cyclic metadata graphs are not supported. Because metadata attributes
/// are represented as MLIR attributes (which form a tree), there is no way to
/// express a metadata node that directly or transitively references itself.
/// LLVM IR permits such cycles (e.g. `!0 = !{!0}`), but they cannot be
/// represented here and will not round-trip through this op.
///
/// Example:
/// ```mlir
/// llvm.named_metadata "foo.version" [
///   #llvm.md_node<#llvm.md_const<2 : i32>,
///                 #llvm.md_const<9 : i32>,
///                 #llvm.md_const<0 : i32>
///   >
/// ]
/// llvm.named_metadata "foo.kernel" [
///   #llvm.md_node<
///     #llvm.md_func<@my_kernel>,
///     #llvm.md_node<>,
///     #llvm.md_node<
///       #llvm.md_node<#llvm.md_const<0 : i32>,
///                     #llvm.md_string<"foo.buffer">
///       >
///     >
///   >
/// ]
/// ```
#[mlir::op("llvm.named_metadata", format = "$metadata_name $nodes attr-dict", ods("metadata_name" = C::Str))]
pub struct NamedMetadataOp<'a> {
    pub metadata_name: Attribute<'a>,
    pub nodes: Attribute<'a>,
}
