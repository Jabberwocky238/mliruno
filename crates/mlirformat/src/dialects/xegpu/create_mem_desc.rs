#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.create_mem_desc`: Create a memory descriptor.
///
/// Creates a memory descriptor from a shared local memory (SLM) buffer, and xegpu
/// specific memory layout. The resulting memory descriptor has to have the same size
/// as the underlying shared local memory.
///
/// Arguments:
///  - `source` : 1D or 2D statically shaped memref, representing the raw SLM buffer. The provided memref must be contiguous.
///
/// Results:
///  - `mem_desc` : the memory descriptor (1D or higher).
///
/// Example (1D):
/// ```mlir
///   %mdesc = xegpu.create_mem_desc %mref
///     : memref<128xi8, 3> -> !xegpu.mem_desc<64xf16>
/// ```
///
/// Example (2D with layout):
/// ```mlir
///   %mdesc = xegpu.create_mem_desc %mref
///     : memref<4096xi8, 3>
///       -> !xegpu.mem_desc<32x64xf16, #xegpu.mem_layout<stride = [1, 32], block = [16, 16]>>
/// ```
#[mlir::op("xegpu.create_mem_desc", format = "$source prop-dict attr-dict `` `:` type($source) `->` qualified(type($mem_desc))", results(mem_desc), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CreateMemDescOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(strip = "xegpu.mem_desc")]
    pub mem_desc: Type<'a>,
}
