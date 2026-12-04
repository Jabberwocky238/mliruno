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
#[mlir::op(
    "omp.free_shared_mem",
    format = "` ` `[` $mem_array_size `x` $mem_elem_type `:` `(` type($mem_array_size) `)` oilist(`align` `(` $mem_alignment `)`) `]` $heapref `:` type($heapref) attr-dict",
    effects(
        free(op),
        free(operand = 3)
    ),
    ods(
        "mem_elem_type" = C::Type(None),
        "mem_alignment" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(1),
            cases: None
        }
    ),
    kinds(operands = [
        K::Integer,
        K::Any
    ]),
    types(
        "mem_array_size" = Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        "heapref" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept free_shared_mem_accept_0 {
            input: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.alloca_memory_space", 5 : ui32>>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} {
  llvm.func @device_shared_mem(%n0: i32, %n1: i64) attributes {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (to)>} {
    %0 = omp.alloc_shared_mem %n0 x i64 : (i32) -> !llvm.ptr

    %1 = omp.alloc_shared_mem %n1 x i64 : (i64) -> !llvm.ptr

    %2 = omp.alloc_shared_mem %n1 x vector<16xf32> : (i64) -> !llvm.ptr

    %3 = omp.alloc_shared_mem %n1 x vector<16xf32> : (i64) align(128) -> !llvm.ptr

    omp.free_shared_mem [%n0 x i64 : (i32)] %0 : !llvm.ptr

    omp.free_shared_mem [%n1 x i64 : (i64)] %1 : !llvm.ptr

    omp.free_shared_mem [%n1 x vector<16xf32> : (i64)] %2 : !llvm.ptr

    omp.free_shared_mem [%n1 x vector<16xf32> : (i64) align(128)] %3 : !llvm.ptr
    llvm.return
  }
}
"#,
            custom: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} {
  llvm.func @device_shared_mem(%arg0: i32, %arg1: i64) attributes {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (to)>} {
    %0 = omp.alloc_shared_mem %arg0 x i64 : (i32) -> !llvm.ptr
    %1 = omp.alloc_shared_mem %arg1 x i64 : (i64) -> !llvm.ptr
    %2 = omp.alloc_shared_mem %arg1 x vector<16xf32> : (i64) -> !llvm.ptr
    %3 = omp.alloc_shared_mem %arg1 x vector<16xf32> : (i64) align(128) -> !llvm.ptr
    omp.free_shared_mem [%arg0 x i64 : (i32)] %0 : !llvm.ptr
    omp.free_shared_mem [%arg1 x i64 : (i64)] %1 : !llvm.ptr
    omp.free_shared_mem [%arg1 x vector<16xf32> : (i64)] %2 : !llvm.ptr
    omp.free_shared_mem [%arg1 x vector<16xf32> : (i64) align(128)] %3 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "device_shared_mem", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i64):
    %0 = "omp.alloc_shared_mem"(%arg0) <{mem_elem_type = i64}> : (i32) -> !llvm.ptr
    %1 = "omp.alloc_shared_mem"(%arg1) <{mem_elem_type = i64}> : (i64) -> !llvm.ptr
    %2 = "omp.alloc_shared_mem"(%arg1) <{mem_elem_type = vector<16xf32>}> : (i64) -> !llvm.ptr
    %3 = "omp.alloc_shared_mem"(%arg1) <{mem_alignment = 128 : i64, mem_elem_type = vector<16xf32>}> : (i64) -> !llvm.ptr
    "omp.free_shared_mem"(%arg0, %0) <{mem_elem_type = i64}> : (i32, !llvm.ptr) -> ()
    "omp.free_shared_mem"(%arg1, %1) <{mem_elem_type = i64}> : (i64, !llvm.ptr) -> ()
    "omp.free_shared_mem"(%arg1, %2) <{mem_elem_type = vector<16xf32>}> : (i64, !llvm.ptr) -> ()
    "omp.free_shared_mem"(%arg1, %3) <{mem_alignment = 128 : i64, mem_elem_type = vector<16xf32>}> : (i64, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (to)>} : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} : () -> ()

"#,
        }
    }
}
