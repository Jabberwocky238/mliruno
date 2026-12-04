#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.extract_aligned_pointer_as_index`: Extracts a memref's underlying aligned pointer as an index
///
/// Extracts the underlying aligned pointer as an index.
///
/// This operation is useful for lowering to lower-level dialects while still
/// avoiding the need to define a pointer type in higher-level dialects such as
/// the memref dialect.
///
/// This operation is intended solely as step during lowering, it has no side
/// effects. A reverse operation that creates a memref from an index interpreted
/// as a pointer is explicitly discouraged.
///
/// Example:
///
/// ```text
///   %0 = memref.extract_aligned_pointer_as_index %arg : memref<4x4xf32> -> index
///   %1 = arith.index_cast %0 : index to i64
///   %2 = llvm.inttoptr %1 : i64 to !llvm.ptr
///   call @foo(%2) : (!llvm.ptr) ->()
/// ```
#[mlir::op("memref.extract_aligned_pointer_as_index", asm_name = "intptr", format = "$source `:` type($source) `->` qualified(type($aligned_pointer)) attr-dict", results(aligned_pointer), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::MemRef], results = [K::Index]))]
pub struct ExtractAlignedPointerAsIndexOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub aligned_pointer: Type<'a>,
}
