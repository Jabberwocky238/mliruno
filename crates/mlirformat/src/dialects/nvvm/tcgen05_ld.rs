#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.ld`: tensor memory load instructions
///
/// Instruction `tcgen05.ld` asynchronously loads data from the Tensor Memory at
/// the location specified by the 32-bit address operand `tmemAddr` into the
/// destination register `res`, collectively across all threads of the warps.
///
/// The `shape` and the `num` attribute together determines the total
/// dimension of the data which is loaded from the Tensor Memory. The `shape`
/// attribute indicates the base dimension of data to be accessed as described
/// in the Data Movement Shape. The `num` attribute indicates the repeat
/// factor on the base dimension resulting in the total dimension of the data
/// that is accessed.
///
/// The shape `16x32bx2` performs two accesses into Tensor Memory of the shape
/// `16x32b`. The base address of the first access is specified by `tmemAddr`
/// and the base address of the second access is specified by
/// `tmemAddr + offset`, where `offset` is an immediate argument.
///
/// The unit attribute `pack` can be used to pack two 16-bit
/// elements from adjacent columns into a single 32-bit element during the load.
///
/// The following table describes the size of the vector for various combinations
/// of `num` and `shape` attributes:
/// ```text
/// |=====================================================================|
/// | num/shape      |     16x32bx2/16x64b/32x32b |  16x128b   | 16x256b  |
/// |=====================================================================|
/// | x1             |          1                 |    2       |    4     |
/// | x2             |          2                 |    4       |    8     |
/// | x4             |          4                 |    8       |    16    |
/// | x8             |          8                 |    16      |    32    |
/// | x16            |          16                |    32      |    64    |
/// | x32            |          32                |    64      |    128   |
/// | x64            |          64                |    128     |    NA    |
/// | x128           |          128               |    NA      |    NA    |
/// |=====================================================================|
/// ```
///
/// Example:
/// ```mlir
///   nvvm.tcgen05.ld %tmemAddr, %offset pack {
///     shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>,
///   } : <2xi32>
/// ```
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instructions-tcgen05-st)
#[mlir::op("nvvm.tcgen05.ld", format = "$tmemAddr (`,` $offset^)? (`pack` $pack^)? attr-dict `:` type($res)", results(res), traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("pack" = C::Unit, "shape" = C::DialectCases("nvvm.tcgen05_ldst_shape", Pick::OneOf(&["shape_16x64b", "shape_16x128b", "shape_16x256b", "shape_32x32b", "shape_16x32bx2"]))), kinds(results = [K::Vector]))]
pub struct Tcgen05LdOp<'a> {
    #[slot(tmem_addr_ty, name = "tmemAddr")]
    pub tmem_addr: ValueId,
    #[slot(offset_ty)]
    pub offset: Vec<ValueId>,
    pub pack: bool,
    #[attr(dialect = "nvvm.tcgen05_ldst_shape")]
    pub shape: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub tmem_addr_ty: Type<'a>,
    #[dtype(is = i64)]
    pub offset_ty: Type<'a>,
    pub res: Type<'a>,
}
