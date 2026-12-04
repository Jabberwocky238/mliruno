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
#[mlir::op(
    "nvvm.tcgen05.ld",
    format = "$tmemAddr (`,` $offset^)? (`pack` $pack^)? attr-dict `:` type($res)",
    results(res),
    traits(NVVMRequiresSM = [
        1002,
        1012,
        1102
    ]),
    ods(
        "pack" = C::Unit,
        "shape" = C::DialectCases(
            "nvvm.tcgen05_ldst_shape",
            Pick::OneOf(&[
                "shape_16x64b",
                "shape_16x128b",
                "shape_16x256b",
                "shape_32x32b",
                "shape_16x32bx2"
            ])
        )
    ),
    kinds(results = [K::Vector]),
    types(
        "tmemAddr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ]),
        "offset" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "res" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    1
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    32
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    64
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    128
                )
            ])
        ])
    )
)]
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_ld_upstream {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x256b(%tmemAddr : !llvm.ptr<6>) {

  %ldv4 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128 x i32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x256b(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    %1 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    %2 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    %3 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    %4 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    %5 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0 = "nvvm.tcgen05.ld"(%arg0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %1 = "nvvm.tcgen05.ld"(%arg0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %2 = "nvvm.tcgen05.ld"(%arg0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %3 = "nvvm.tcgen05.ld"(%arg0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %4 = "nvvm.tcgen05.ld"(%arg0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %5 = "nvvm.tcgen05.ld"(%arg0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_ld_cover_0 {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x256b_pack(%tmemAddr : !llvm.ptr<6>) {

  %ldv4 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128 x i32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x256b_pack(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    %1 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    %2 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    %3 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    %4 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    %5 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0 = "nvvm.tcgen05.ld"(%arg0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %1 = "nvvm.tcgen05.ld"(%arg0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %2 = "nvvm.tcgen05.ld"(%arg0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %3 = "nvvm.tcgen05.ld"(%arg0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %4 = "nvvm.tcgen05.ld"(%arg0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %5 = "nvvm.tcgen05.ld"(%arg0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_ld_cover_1 {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x32bx2(%tmemAddr : !llvm.ptr<6>) {

  %halfSplitOffset = llvm.mlir.constant(2:i64) : i64

  %ldv1 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x i32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x32bx2(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(2 : i64) : i64
    %1 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1xi32>
    %2 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>
    %3 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>
    %4 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>
    %5 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>
    %6 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>
    %7 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>
    %8 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %1 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<1xi32>
    %2 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<2xi32>
    %3 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<4xi32>
    %4 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<8xi32>
    %5 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<16xi32>
    %6 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<32xi32>
    %7 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<64xi32>
    %8 = "nvvm.tcgen05.ld"(%arg0, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
