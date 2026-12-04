#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.dynamic_shared_memory`: Get the memref for dynamic shared memory
///
/// This operation provides a memref pointer to the start of dynamic shared
/// memory, often referred to as workgroup memory. It's important to note that
/// this dynamic shared memory needs to be allocated at kernel launch. One can
/// conveniently utilize the `dynamic_shared_memory_size` parameter of
/// `gpu.launch` for this purpose.
///
/// Examples:
/// ```mlir
/// %0 = gpu.dynamic.shared.memory : memref<?xi8, #gpu.address_space<workgroup>>
/// %1 = memref.view %0[%c8192][] : memref<?xi8, #gpu.address_space<workgroup>>
///                         to memref<32x64xf32, #gpu.address_space<workgroup>>
/// %2 = memref.view %0[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>>
///                         to memref<32x64xf32, #gpu.address_space<workgroup>>
/// ```
#[mlir::op("gpu.dynamic_shared_memory", format = "attr-dict `:` type($resultMemref)", results(result_memref), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::MemRef]))]
pub struct DynamicSharedMemoryOp<'a> {
    #[dtype(name = "resultMemref")]
    pub result_memref: Type<'a>,
}
