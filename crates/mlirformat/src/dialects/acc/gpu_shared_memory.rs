#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.gpu_shared_memory`: GPU workgroup (shared) memory allocation in a compute region
///
/// Represents a GPU workgroup-memory allocation in a compute region.
/// The result is a typed `memref` view into a byte slab which is later
/// replaced by `memref.view` into a dynamic shared-memory blob at the
/// byte offset within the workgroup allocation.
///
/// Each operation occupies a distinct slot in that collective allocation.
/// `static_upper_bound_bytes` is the conservative byte-size upper bound for
/// the slot. `dynamic_sizes` supply values for dynamic memref result
/// dimensions. The in-kernel layout of the slot is given by
/// `static_upper_bound_bytes` and `dynamic_sizes`.
///
/// Optional `dynamic_shared_memory_scaling_bytes` and
/// `dynamic_shared_memory_fixed_bytes` parameterize
/// `dynamic_shared_memory_size` when the slot footprint depends on launch
/// geometry. They must be specified together. When present:
///
///   dynamic_shared_memory_size =
///       dynamic_shared_memory_scaling_bytes * W
///       + dynamic_shared_memory_fixed_bytes
///
/// where `W` is the launch width that scales the allocation.
///
/// This linear model arises for `acc.cache` regions with dynamic bounds: one
/// cache dimension grows with the thread-parallel launch width, while
/// `dynamic_shared_memory_fixed_bytes` covers bytes that do not scale (for
/// example overlap cells at cache tile boundaries so threads can read
/// neighboring source elements without extra global memory traffic).
/// For a 1D dynamic cache with stencil extent `E`:
///
///   dynamic_shared_memory_fixed_bytes =
///       (E - 1) * dynamic_shared_memory_scaling_bytes
///
/// ```text
/// Global array:  ... | a | b | c | d | e | f | ...
///                       [---- cached tile ----]
/// Thread 0 primary:     a       (reads neighbor b)
/// Thread 1 primary:         b   (reads neighbors a, c)
/// ...
/// Scaling portion:  dynamic_shared_memory_scaling_bytes * W
/// Fixed portion:    dynamic_shared_memory_fixed_bytes  ((E - 1) cells)
/// ```
///
/// The scaling attributes affect only `dynamic_shared_memory_size`, not
/// the slot layout. For purely static allocations both are omitted and
/// `dynamic_shared_memory_size` is the sum of aligned
/// `static_upper_bound_bytes` across all slots.
///
/// Example:
///
/// ```mlir
/// %sz = arith.constant 128 : index
/// %cache = acc.gpu_shared_memory(%sz)
///     {num_copies = 1 : i64,
///      static_upper_bound_bytes = 1560 : i64,
///      dynamic_shared_memory_scaling_bytes = 12 : i64,
///      dynamic_shared_memory_fixed_bytes = 24 : i64}
///     : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
/// ```
#[mlir::op("acc.gpu_shared_memory", format = "(`(` $dynamic_sizes^ `)`)? attr-dict `:` functional-type($dynamic_sizes, $result)", results(result), effects(alloc(result = 0)), ods("num_copies" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "static_upper_bound_bytes" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "dynamic_shared_memory_scaling_bytes" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "dynamic_shared_memory_fixed_bytes" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct GPUSharedMemoryOp<'a> {
    #[slot(dynamic_sizes_ty)]
    pub dynamic_sizes: Vec<ValueId>,
    #[attr(int = "i64")]
    pub num_copies: Attribute<'a>,
    #[attr(int = "i64")]
    pub static_upper_bound_bytes: Attribute<'a>,
    #[attr(int = "i64")]
    pub dynamic_shared_memory_scaling_bytes: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub dynamic_shared_memory_fixed_bytes: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}
