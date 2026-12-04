#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.memory_space_cast`: memref memory space cast operation
///
/// This operation casts memref values between memory spaces.
/// The input and result will be memrefs of the same types and shape that alias
/// the same underlying memory, though, for some casts on some targets,
/// the underlying values of the pointer stored in the memref may be affected
/// by the cast.
///
/// The input and result must have the same shape, element type, rank, and layout.
///
/// If the source and target address spaces are the same, this operation is a noop.
///
/// Finally, if the target memory-space is the generic/default memory-space,
/// then it is assumed this cast can be bubbled down safely. See the docs of
/// `MemorySpaceCastOpInterface` interface for more details.
///
/// Example:
///
/// ```mlir
/// // Cast a GPU private memory attribution into a generic pointer
/// %2 = memref.memory_space_cast %1 : memref<?xf32, 5> to memref<?xf32>
/// // Cast a generic pointer to workgroup-local memory
/// %4 = memref.memory_space_cast %3 : memref<5x4xi32> to memref<5x34xi32, 3>
/// // Cast between two non-default memory spaces
/// %6 = memref.memory_space_cast %5
///   : memref<*xmemref<?xf32>, 5> to memref<*xmemref<?xf32>, 3>
/// ```
#[mlir::op("memref.memory_space_cast", asm_name = "memspacecast", format = "$source attr-dict `:` type($source) `to` type($dest)", results(dest), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, MemRefsNormalizable, SameOperandsAndResultElementType, SameOperandsAndResultShape), effects(), kinds(operands = [K::MemRef], results = [K::MemRef]))]
pub struct MemorySpaceCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}
