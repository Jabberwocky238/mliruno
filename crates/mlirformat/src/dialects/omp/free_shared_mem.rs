#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.free_shared_mem`: free shared memory
///
/// Deallocates shared memory that was previously allocated by an
/// `omp.alloc_shared_mem` operation. After this operation, the deallocated
/// memory is in an undefined state and should not be accessed.
///
/// ```mlir
///   // Example of allocating and freeing shared memory.
///   %ptr_shared = omp.alloc_shared_mem %size x i32 : (i64) -> !llvm.ptr
///   // ...
///   omp.free_shared_mem [%size x i32 : (i64)] %ptr_shared : !llvm.ptr
/// ```
///
/// The `heapref` operand represents the pointer to shared memory to be
/// deallocated, previously returned by `omp.alloc_shared_mem`.
///
/// The `mem_elem_type` is the type of the object the memory allocation refers
/// to. It is used to calculate the size of the allocation.
///
/// The `mem_array_size` is the number of objects.
///
/// The optional `mem_alignment` is used to specify the alignment for each
/// element. If not set, the `DataLayout` defaults will be used instead.
#[mlir::op("omp.free_shared_mem", format = "` ` `[` $mem_array_size `x` $mem_elem_type `:` `(` type($mem_array_size) `)` oilist( `align` `(` $mem_alignment `)` ) `]` $heapref `:` type($heapref) attr-dict", effects(free(op), free(operand = 3)), ods("mem_elem_type" = C::Type(None), "mem_alignment" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }), kinds(operands = [K::Integer, K::Any]))]
pub struct FreeSharedMemOp<'a> {
    #[slot(mem_array_size_ty)]
    pub mem_array_size: ValueId,
    #[slot(heapref_ty)]
    pub heapref: ValueId,
    pub mem_elem_type: Attribute<'a>,
    #[attr(int = "i64")]
    pub mem_alignment: Option<Attribute<'a>>,
    pub mem_array_size_ty: Type<'a>,
    pub heapref_ty: Type<'a>,
}
