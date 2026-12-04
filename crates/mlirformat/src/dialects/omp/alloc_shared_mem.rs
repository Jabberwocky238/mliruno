#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.alloc_shared_mem`: allocate storage on shared memory for objects of a given type
///
/// Allocates memory shared across threads of a team for an object of the given
/// type. Returns a pointer representing the allocated memory. The memory is
/// uninitialized after allocation. Operations must be paired with
/// `omp.free_shared` to avoid memory leaks.
///
/// ```mlir
///   // Allocate an i32 vector with %size elements and aligned to 8 bytes.
///   %ptr_shared = omp.alloc_shared_mem %size x i32 : (i64) align(8) -> !llvm.ptr
///   // ...
///   omp.free_shared_mem [%size x i32 : (i64) align(8)] %ptr_shared : !llvm.ptr
/// ```
///
/// The `mem_elem_type` is the type of the object the memory allocation refers
/// to. It is used to calculate the size of the allocation.
///
/// The `mem_array_size` is the number of objects.
///
/// The optional `mem_alignment` is used to specify the alignment for each
/// element. If not set, the `DataLayout` defaults will be used instead.
#[mlir::op("omp.alloc_shared_mem", format = "$mem_array_size `x` $mem_elem_type `:` `(` type($mem_array_size) `)` oilist( `align` `(` $mem_alignment `)` ) `->` qualified(type($result)) attr-dict", results(result), effects(alloc(op)), ods("mem_elem_type" = C::Type(None), "mem_alignment" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }), kinds(operands = [K::Integer]))]
pub struct AllocSharedMemOp<'a> {
    #[slot(mem_array_size_ty)]
    pub mem_array_size: ValueId,
    pub mem_elem_type: Attribute<'a>,
    #[attr(int = "i64")]
    pub mem_alignment: Option<Attribute<'a>>,
    pub mem_array_size_ty: Type<'a>,
    pub result: Type<'a>,
}
