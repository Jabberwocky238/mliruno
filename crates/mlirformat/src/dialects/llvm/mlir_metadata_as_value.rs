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
#[mlir::op(
    "llvm.mlir.metadata_as_value",
    format = "$metadata attr-dict",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects()
)]
pub struct MetadataAsValueOp<'a> {
    pub metadata: Attribute<'a>,
    #[dtype(is = "!llvm.metadata")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_metadata_as_value_accept_0 {
            input: r#"llvm.func @metadata_as_value_dedup() -> i32 {
  %0 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
  %1 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
  %2 = llvm.call_intrinsic "llvm.read_register.i32"(%0) : (!llvm.metadata) -> i32
  %3 = llvm.call_intrinsic "llvm.read_register.i32"(%1) : (!llvm.metadata) -> i32
  %4 = llvm.add %2, %3 : i32
  llvm.return %4 : i32
}
"#,
            custom: r#"module {
  llvm.func @metadata_as_value_dedup() -> i32 {
    %0 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
    %1 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
    %2 = llvm.call_intrinsic "llvm.read_register.i32"(%0) : (!llvm.metadata) -> i32
    %3 = llvm.call_intrinsic "llvm.read_register.i32"(%1) : (!llvm.metadata) -> i32
    %4 = llvm.add %2, %3 : i32
    llvm.return %4 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "metadata_as_value_dedup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.metadata_as_value"() <{metadata = #llvm.md_node<#llvm.md_string<"sp">>}> : () -> !llvm.metadata
    %1 = "llvm.mlir.metadata_as_value"() <{metadata = #llvm.md_node<#llvm.md_string<"sp">>}> : () -> !llvm.metadata
    %2 = "llvm.call_intrinsic"(%0) <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.read_register.i32", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.metadata) -> i32
    %3 = "llvm.call_intrinsic"(%1) <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.read_register.i32", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.metadata) -> i32
    %4 = "llvm.add"(%2, %3) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
