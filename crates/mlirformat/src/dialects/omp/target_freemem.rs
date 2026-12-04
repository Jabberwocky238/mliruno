#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.target_freemem`: free memory on an openmp device
///
/// Deallocates memory on the specified OpenMP device that was previously
/// allocated by an `omp.target_allocmem` operation. After this operation, the
/// deallocated memory is in an undefined state and should not be accessed.
/// It is crucial to ensure that all accesses to the memory region are completed
/// before `omp.target_freemem` is called to avoid undefined behavior.
///
/// * `$device`: The integer ID of the OpenMP device from which the memory will be freed.
/// * `$heapref`: The integer value representing the device pointer to the memory
///   to be deallocated, which was previously returned by `omp.target_allocmem`.
///
/// ```mlir
///   // Example of allocating and freeing memory on an OpenMP device
///   %device_id = arith.constant 0 : i32
///   %allocated_ptr = omp.target_allocmem %device_id : i32, vector<3x3xi32>
///   // ... operations using %allocated_ptr on the device ...
///   omp.target_freemem %device_id, %allocated_ptr : i32, i64
/// ```
#[mlir::op("omp.target_freemem", format = "$device `,` $heapref attr-dict `:` type($device) `,` qualified(type($heapref))", effects(free(op), free(operand = 0), free(operand = 1)), kinds(operands = [K::Integer, K::Integer]))]
pub struct TargetFreeMemOp<'a> {
    #[slot(device_ty)]
    pub device: ValueId,
    #[slot(heapref_ty)]
    pub heapref: ValueId,
    pub device_ty: Type<'a>,
    #[dtype(is = i64)]
    pub heapref_ty: Type<'a>,
}
