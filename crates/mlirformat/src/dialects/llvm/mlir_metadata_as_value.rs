#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.metadata_as_value`: Wraps an LLVM `metadata` constant so it can be used as an SSA value.
///
/// Materializes an `!llvm.metadata` SSA value that mirrors LLVM IR's
/// `llvm::MetadataAsValue`: a wrapper that lifts an arbitrary
/// `llvm::Metadata` node into the value domain so it can be used as an
/// operand to instructions that take `metadata` arguments (for example the
/// constrained floating-point intrinsics or `llvm.read_register`).
///
/// The wrapped metadata is described by the `metadata` attribute, which
/// must be one of the LLVM dialect's metadata-attribute classes:
///
/// * `#llvm.md_string<"...">` -> `llvm::MDString`.
/// * `#llvm.md_const<...>` -> `llvm::ConstantAsMetadata`.
/// * `#llvm.md_func<@symbol>` -> `llvm::ValueAsMetadata` of a function.
/// * `#llvm.md_node<...>` -> `llvm::MDNode` over any of the above.
///
/// These can be nested arbitrarily to form metadata trees. Lowering to LLVM
/// IR materialises the corresponding `llvm::Metadata` via the dialect's
/// metadata-attribute converter and wraps the result with
/// `llvm::MetadataAsValue::get(ctx, md)`.
///
/// Example:
///
/// ```mlir
/// // Rounding-mode operand of a constrained-FP intrinsic:
/// %rm = llvm.mlir.metadata_as_value #llvm.md_string<"round.tonearest">
///     : !llvm.metadata
/// // Named-register metadata for llvm.read_register:
/// %nr = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
///     : !llvm.metadata
/// ```
#[mlir::op("llvm.mlir.metadata_as_value", format = "$metadata attr-dict", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct MetadataAsValueOp<'a> {
    pub metadata: Attribute<'a>,
    #[dtype(is = "!llvm.metadata")]
    pub res: Type<'a>,
}
