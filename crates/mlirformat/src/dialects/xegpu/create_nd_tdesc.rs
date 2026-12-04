#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.create_nd_tdesc`: Create nd-tensor descriptor operation
///
/// The "create_nd_tdesc" operation creates a TensorDescType which represents
/// a sub-view of a 1D/2D memory region inside the one or two innermost dimensions
/// of the source. (It can be extended to support n-D memory region if needed in
/// future). Elements in the subview continuous in each dimension. It encodes the
/// following important information for supporting Intel hardware features:
///
/// Arguments:
/// - `source`: an object representing (starting address/pointer of) a memory region.
///    It can be either a memref object, or simply a pointer represented by uint64_t type.
///    For the case of dynamic memrefs or pointer, the shape and layout information of the
///    memory region should be explicitly passed via `shape` and `strides` parameters.
///
/// - `shape`: the shape information of the memory region pointed by the "source". It is
///      typically encoded via the MemRefType of the source, e.g., memref<4096x4096xf16>.
///     But if "source" is simply a pointer represented as uint64_t type, or a memref
///     type without shape information e.g., memref<?x?xf16>, the shape information has
///     to be explicitly passed via the "shape" and "const_shape" arguments.
///
/// - `strides`: the strides of the memory region pointed by the "source". Similar to shape,
///     it is typically encoded via the MemRefType of the source too. But if "source" is
///     simply a pointer represented as uint64_t type, or a memref type without shape
///     information e.g., memref<?x?xf16>, the strides information has to be explicitly
///     passed via the "strides" and "const_strides" argument.
///
/// Results:
/// - `res`: nd tensor descriptor
///
/// Example 1 (suppose the tensor shape inferred by the compiler is 8x16):
/// ```mlir
/// %0 = memref.alloc() : memref<1024x1024xf32>
/// %1 = xegpu.create_nd_tdesc %0 : memref<1024x1024xf32> -> TensorDesc<8x16xf32>
/// ```
///
/// Example 2 (suppose the tensor shape inferred by the compiler is 8x16):
/// ```mlir
/// %0 = memref.alloc(%h, %w) : memref<?x?xf32>
/// %c1 = arith.constant 1 : index
/// %1 = xegpu.create_nd_tdesc %0, shape:[%h, %w], strides:[%w, %c1]: memref<?x?xf32> -> TensorDesc<8x16xf32>
/// ```
///
/// Example 3 (suppose the tensor shape inferred by the compiler is 8x16):
/// ```mlir
/// %0 = ... : ui64
/// %c1 = arith.constant 1 : index
/// %1 = xegpu.create_nd_tdesc %0, shape:[%h, %w], strides:[%w, %c1]: ui64 -> TensorDesc<8x16xf32>
/// ```
#[mlir::op("xegpu.create_nd_tdesc", format = "$source `` (`,` `shape` `:` custom<DynamicIndexList>($shape, $const_shape)^ `,` `strides``:` custom<DynamicIndexList>($strides, $const_strides))? attr-dict `:` type($source) `->` qualified(type($TensorDesc))", results(tensor_desc), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("const_shape" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "const_strides" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct CreateNdDescOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_shape: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub const_strides: Option<Attribute<'a>>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub shape_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
    #[dtype(name = "TensorDesc", strip = "xegpu.tensor_desc")]
    pub tensor_desc: Type<'a>,
}
