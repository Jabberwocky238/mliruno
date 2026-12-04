#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.st`: tensor memory store instructions
///
/// Instruction `tcgen05.st` asynchronously stores data from the source register `r`
/// into the Tensor Memory at the location specified by the 32-bit address operand
/// `tmemAddr`, collectively across all threads of the warps.
///
/// The `shape` and the `num` attribute together determines the total dimension of
/// the data which is stored to the Tensor Memory. The `shape` indicates the base
/// dimension of data to be accessed. The `num` attribute indicates the repeat
/// factor on the base dimension resulting in the total dimension of the data that
/// is accessed.
///
/// The shape `16x32bx2` performs two accesses into Tensor Memory of the shape
/// `16x32b`. The base address of the first access is specified by `tmemAddr`
/// and the base address of the second access is specified by
/// `tmemAddr + offset`, where `offset` is an immediate argument.
///
/// The unit attribute `unpack` can be used to unpack a 32-bit element
/// in the register into two 16-bit elements and store them in adjacent columns.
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
///   nvvm.tcgen05.st %tmemAddr, %val, %offset unpack {
///     shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>,
///   } : <2xi32>
/// ```
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instructions-tcgen05-st)
#[mlir::op("nvvm.tcgen05.st", format = "$tmemAddr `,` $val (`,` $offset^)? (`unpack` $unpack^)? attr-dict `:` type($val)", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("unpack" = C::Unit, "shape" = C::DialectCases("nvvm.tcgen05_ldst_shape", Pick::OneOf(&["shape_16x64b", "shape_16x128b", "shape_16x256b", "shape_32x32b", "shape_16x32bx2"]))))]
pub struct Tcgen05StOp<'a> {
    #[slot(tmem_addr_ty, name = "tmemAddr")]
    pub tmem_addr: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(offset_ty)]
    pub offset: Vec<ValueId>,
    pub unpack: bool,
    #[attr(dialect = "nvvm.tcgen05_ldst_shape")]
    pub shape: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub tmem_addr_ty: Type<'a>,
    pub val_ty: Type<'a>,
    #[dtype(is = i64)]
    pub offset_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_st_upstream {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x256b(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv4 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=1:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=2:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=4:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=8:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=16:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=32:i32 } : vector<128xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x256b(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg3 {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg0, %arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 1 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg4) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 2 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 4 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg6) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 8 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 16 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg8) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 32 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
