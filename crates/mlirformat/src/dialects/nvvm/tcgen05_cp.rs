#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.cp`: Tcgen05 copy operation
///
/// Instruction tcgen05.cp initiates an asynchronous copy operation from
/// shared memory to the location specified by the address operand `taddr`
/// in the Tensor Memory. The 64-bit register operand `smem_desc` specifies
/// the matrix descriptor representing the source matrix in the shared memory
/// that needs to be copied.
///
/// Example:
/// ```mlir
///   nvvm.tcgen05.cp %taddr, %smem_desc {
///     group = #nvvm.tcgen05_group<cta_2>,
///     shape = #nvvm.tcgen05_cp_shape<shape_64x128b>,
///     multicast = #nvvm.tcgen05_cp_multicast<warpx2_01_23>,
///     srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
///   }
/// ```
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tensorcore-5th-generation-instructions-tcgen05-cp)
#[mlir::op(
    "nvvm.tcgen05.cp",
    format = "$taddr`,` $smem_desc attr-dict",
    traits(NVVMRequiresSM = [
        1002,
        1012,
        1102
    ]),
    ods(
        "shape" = C::DialectCases(
            "nvvm.tcgen05_cp_shape",
            Pick::OneOf(&[
                "shape_128x256b",
                "shape_4x256b",
                "shape_128x128b",
                "shape_64x128b",
                "shape_32x128b"
            ])
        ),
        "group" = C::DialectCases(
            "nvvm.cta_group",
            Pick::OneOf(&[
                "cta_1",
                "cta_2"
            ])
        ),
        "multicast" = C::DialectCases(
            "nvvm.tcgen05_cp_multicast",
            Pick::OneOf(&[
                "none",
                "warpx2_02_13",
                "warpx2_01_23",
                "warpx4"
            ])
        ),
        "srcFormat" = C::DialectCases(
            "nvvm.tcgen05_cp_src_fmt",
            Pick::OneOf(&[
                "b6x16_p32",
                "b4x16_p64"
            ])
        )
    ),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "taddr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ]),
        "smem_desc" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct Tcgen05CpOp<'a> {
    #[slot(taddr_ty)]
    pub taddr: ValueId,
    #[slot(smem_desc_ty)]
    pub smem_desc: ValueId,
    #[attr(dialect = "nvvm.tcgen05_cp_shape")]
    pub shape: Attribute<'a>,
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.tcgen05_cp_multicast", default = "<none>")]
    pub multicast: Option<Attribute<'a>>,
    #[attr(name = "srcFormat", dialect = "nvvm.tcgen05_cp_src_fmt")]
    pub src_format: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub taddr_ty: Type<'a>,
    #[dtype(is = i64)]
    pub smem_desc_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_cp_upstream {
            input: r#"llvm.func @nvvm_tcgen05_cp_4x256b(%taddr : !llvm.ptr<6>, %smem_desc : i64) {
  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}

  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, group = #nvvm.cta_group<cta_2>}

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_4x256b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>
  }
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_4x256b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_cp_4x256b(%arg0: !llvm.ptr<6>, %arg1: i64) {
    nvvm.tcgen05.cp %arg0, %arg1 {shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_cp_4x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64):
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}> : (!llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
