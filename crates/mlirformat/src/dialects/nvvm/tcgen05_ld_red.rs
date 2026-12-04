#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.ld.red`: Tcgen05 tensor memory load and reduce instructions
///
/// Instruction `tcgen05.ld.red` asynchronously loads data from the Tensor
/// Memory at the location specified by the 32-bit address operand `addr` into
/// the destination register `data`, collectively across all threads of the
/// warp. The operation also performs reduction operation specified by `op` on
/// the loaded data across columns in each lane and stored into `redVal`
///
/// The `shape` and the `num` attribute together determines the total
/// dimension of the data which is loaded from the Tensor Memory. The `shape`
/// attribute indicates the base dimension of data to be accessed as described
/// in the Data Movement Shape. The `num` attribute indicates the repeat
/// factor on the base dimension resulting in the total dimension of the data
/// that is accessed.
///
/// The shape `16x32bx2` performs two accesses into Tensor Memory of the shape
/// `16x32b`. The base address of the first access is specified by `addr`
/// and the base address of the second access is specified by
/// `addr + offset`, where `offset` is an immediate argument.
///
/// The following table describes the size of the vector for various combinations
/// of `num` and `shape` attributes:
/// ```text
/// |=============================================|
/// | num/shape      |     16x32bx2/32x32b        |
/// |=============================================|
/// | x2             |             2              |
/// | x4             |             4              |
/// | x8             |             8              |
/// | x16            |             16             |
/// | x32            |             32             |
/// | x64            |             64             |
/// | x128           |             128            |
/// |=============================================|
/// ```
///
/// Example:
/// ```mlir
///   %data, %redval = nvvm.tcgen05.ld.red %addr, %offset {
///     shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>,
///   } : <2xi32>, i32
///
///   %data, %redval = nvvm.tcgen05.ld.red %addr {
///     shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>,
///   } : <2xf32>, f32
/// ```
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instructions-tcgen05-ld)
#[mlir::op("nvvm.tcgen05.ld.red", format = "$op $addr (`,` $offset^)? attr-dict `:` type($data) `,` type($redVal)", results(data, red_val), traits(NVVMRequiresSM = [1013, 1103, 1012, 1032, 1102]), ods("shape" = C::DialectCases("nvvm.tcgen05_ldst_shape", Pick::OneOf(&["shape_16x64b", "shape_16x128b", "shape_16x256b", "shape_32x32b", "shape_16x32bx2"])), "op" = C::DialectCases("nvvm.reduction_kind", Pick::OneOf(&["add", "and", "max", "min", "or", "umax", "umin", "xor", "fmin", "fmax"])), "abs" = C::Unit, "nan" = C::Unit), kinds(results = [K::Vector, K::Any]))]
pub struct Tcgen05LdRedOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(offset_ty)]
    pub offset: Vec<ValueId>,
    #[attr(dialect = "nvvm.tcgen05_ldst_shape")]
    pub shape: Attribute<'a>,
    #[attr(dialect = "nvvm<reduction_kind")]
    pub op: Attribute<'a>,
    pub abs: bool,
    pub nan: bool,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub addr_ty: Type<'a>,
    #[dtype(is = i64)]
    pub offset_ty: Type<'a>,
    pub data: Type<'a>,
    #[dtype(name = "redVal")]
    pub red_val: Type<'a>,
}
