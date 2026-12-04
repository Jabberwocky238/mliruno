#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctaid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        NVVMRequiresSM = [900]
    ),
    effects(),
    kinds(results = [K::Integer]),
    types("res" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct ClusterDimBlocksYOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept read_ptx_sreg_cluster_nctaid_y_written {
            input: r#"func.func @f() {
  %r = "nvvm.read.ptx.sreg.cluster.nctaid.y"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = nvvm.read.ptx.sreg.cluster.nctaid.y : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "nvvm.read.ptx.sreg.cluster.nctaid.y"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept read_ptx_sreg_cluster_nctaid_y_hand_cover_0 {
            input: r#"llvm.func @f() -> i32 {
  %0 = nvvm.read.ptx.sreg.cluster.nctaid.y range <i32, 0, 64> : i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @f() -> i32 {
    %0 = nvvm.read.ptx.sreg.cluster.nctaid.y range <i32, 0, 64> : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "nvvm.read.ptx.sreg.cluster.nctaid.y"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
