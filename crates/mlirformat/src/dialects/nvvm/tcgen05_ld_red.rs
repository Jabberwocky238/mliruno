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
#[mlir::op(
    "nvvm.tcgen05.ld.red",
    format = "$op $addr (`,` $offset^)? attr-dict `:` type($data) `,` type($redVal)",
    results(
        data,
        red_val
    ),
    traits(NVVMRequiresSM = [
        1013,
        1103,
        1012,
        1032,
        1102
    ]),
    ods(
        "shape" = C::DialectCases(
            "nvvm.tcgen05_ldst_shape",
            Pick::OneOf(&[
                "shape_16x64b",
                "shape_16x128b",
                "shape_16x256b",
                "shape_32x32b",
                "shape_16x32bx2"
            ])
        ),
        "op" = C::DialectCases(
            "nvvm.reduction_kind",
            Pick::OneOf(&[
                "add",
                "and",
                "max",
                "min",
                "or",
                "umax",
                "umin",
                "xor",
                "fmin",
                "fmax"
            ])
        ),
        "abs" = C::Unit,
        "nan" = C::Unit
    ),
    kinds(results = [
        K::Vector,
        K::Any
    ]),
    types(
        "addr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ]),
        "offset" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "data" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F32)
            ])),
            Tp::Or(&[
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
        ]),
        "redVal" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32)
        ])
    )
)]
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_ld_red_upstream {
            input: r#"llvm.func @nvvm_tcgen05_ld_32x32b_min_abs_nan(%addr : !llvm.ptr<6>) {


  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<128 x f32>, f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_32x32b_min_abs_nan(%arg0: !llvm.ptr<6>) {
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xf32>, f32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xf32>, f32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xf32>, f32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xf32>, f32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xf32>, f32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xf32>, f32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xf32>, f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_min_abs_nan", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xf32>, f32)
    %1:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xf32>, f32)
    %2:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xf32>, f32)
    %3:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xf32>, f32)
    %4:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xf32>, f32)
    %5:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xf32>, f32)
    %6:2 = "nvvm.tcgen05.ld.red"(%arg0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_ld_red_cover_0 {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x32bx2_min_nan_abs(%addr : !llvm.ptr<6>) {

  %offset = llvm.mlir.constant(0: i64) : i64

  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<128 x f32>, f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x32bx2_min_nan_abs(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xf32>, f32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xf32>, f32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xf32>, f32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xf32>, f32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xf32>, f32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xf32>, f32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xf32>, f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_min_nan_abs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %1:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xf32>, f32)
    %2:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xf32>, f32)
    %3:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xf32>, f32)
    %4:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xf32>, f32)
    %5:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xf32>, f32)
    %6:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xf32>, f32)
    %7:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_ld_red_cover_1 {
            input: r#"llvm.func @nvvm_tcgen05_ld_32x32b_min(%addr : !llvm.ptr<6>) {


  %data, %redval = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x i32>, i32

  %data1, %redval1 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x i32>, i32

  %data2, %redval2 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x i32>, i32

  %data3, %redval3 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x i32>, i32

  %data4, %redval4 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x i32>, i32

  %data5, %redval5 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x i32>, i32

  %data6, %redval6 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x i32>, i32

  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x f32>, f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_32x32b_min(%arg0: !llvm.ptr<6>) {
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>, i32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>, i32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>, i32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>, i32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>, i32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>, i32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>, i32
    %data_12, %redVal_13 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xf32>, f32
    %data_14, %redVal_15 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xf32>, f32
    %data_16, %redVal_17 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xf32>, f32
    %data_18, %redVal_19 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xf32>, f32
    %data_20, %redVal_21 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xf32>, f32
    %data_22, %redVal_23 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xf32>, f32
    %data_24, %redVal_25 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xf32>, f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_min", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xi32>, i32)
    %1:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xi32>, i32)
    %2:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xi32>, i32)
    %3:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xi32>, i32)
    %4:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xi32>, i32)
    %5:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xi32>, i32)
    %6:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xi32>, i32)
    %7:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xf32>, f32)
    %8:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xf32>, f32)
    %9:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xf32>, f32)
    %10:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xf32>, f32)
    %11:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xf32>, f32)
    %12:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xf32>, f32)
    %13:2 = "nvvm.tcgen05.ld.red"(%arg0) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
