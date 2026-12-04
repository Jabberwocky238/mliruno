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
#[mlir::op(
    "omp.target_freemem",
    format = "$device `,` $heapref attr-dict `:` type($device) `,` qualified(type($heapref))",
    effects(
        free(op),
        free(operand = 0),
        free(operand = 1)
    ),
    kinds(operands = [
        K::Integer,
        K::Integer
    ]),
    types(
        "device" = Tp::Int(
            None,
            None
        ),
        "heapref" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct TargetFreeMemOp<'a> {
    #[slot(device_ty)]
    pub device: ValueId,
    #[slot(heapref_ty)]
    pub heapref: ValueId,
    pub device_ty: Type<'a>,
    #[dtype(is = i64)]
    pub heapref_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept target_freemem_accept_0 {
            input: r#"llvm.func @test_alloc_free_i64() -> () {
  %device = llvm.mlir.constant(0 : i32) : i32
  %1 = omp.target_allocmem %device : i32, i64
  omp.target_freemem %device, %1 : i32, i64
  llvm.return
}

llvm.func @test_alloc_free_vector_1d_f32() -> () {
  %device = llvm.mlir.constant(0 : i32) : i32
  %1 = omp.target_allocmem %device : i32, vector<16xf32>
  omp.target_freemem %device, %1 : i32, i64
  llvm.return
}

llvm.func @test_alloc_free_vector_2d_f32() -> () {
  %device = llvm.mlir.constant(0 : i32) : i32
  %1 = omp.target_allocmem %device : i32, vector<16x16xf32>
  omp.target_freemem %device, %1 : i32, i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_alloc_free_i64() {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = omp.target_allocmem %0 : i32, i64
    omp.target_freemem %0, %1 : i32, i64
    llvm.return
  }
  llvm.func @test_alloc_free_vector_1d_f32() {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = omp.target_allocmem %0 : i32, vector<16xf32>
    omp.target_freemem %0, %1 : i32, i64
    llvm.return
  }
  llvm.func @test_alloc_free_vector_2d_f32() {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = omp.target_allocmem %0 : i32, vector<16x16xf32>
    omp.target_freemem %0, %1 : i32, i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_alloc_free_i64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %4 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %5 = "omp.target_allocmem"(%4) <{in_type = i64, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> i64
    "omp.target_freemem"(%4, %5) : (i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_alloc_free_vector_1d_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "omp.target_allocmem"(%2) <{in_type = vector<16xf32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> i64
    "omp.target_freemem"(%2, %3) : (i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_alloc_free_vector_2d_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "omp.target_allocmem"(%0) <{in_type = vector<16x16xf32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> i64
    "omp.target_freemem"(%0, %1) : (i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
