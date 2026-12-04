#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Read a hardware register for thread/workgroup/cluster identification.
/// An optional `range` attribute can constrain the returned value.
///
/// Example:
/// ```mlir
/// // Read the workitem id in the x dimension.
/// %0 = rocdl.workitem.id.x : i32
///
/// // Read with a known range constraint.
/// %1 = rocdl.workitem.id.x range <i32, 0, 64> : i32
/// ```
#[mlir::op(
    "rocdl.cluster.workgroup.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects()
)]
pub struct ClusterWorkgroupIdXOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_workgroup_id_x_written {
            input: r#"func.func @f() {
  %r = "rocdl.cluster.workgroup.id.x"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = rocdl.cluster.workgroup.id.x : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "rocdl.cluster.workgroup.id.x"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_workgroup_id_x_cover_0 {
            input: r#"llvm.func @rocdl_special_regs() -> i32 {
  %1 = rocdl.workitem.id.x : i32
  %2 = rocdl.workitem.id.y : i32
  %3 = rocdl.workitem.id.z : i32
  %4 = rocdl.workgroup.id.x : i32
  %5 = rocdl.workgroup.id.y : i32
  %6 = rocdl.workgroup.id.z : i32
  %7 = rocdl.cluster.id.x : i32
  %8 = rocdl.cluster.id.y : i32
  %9 = rocdl.cluster.id.z : i32
  %10 = rocdl.cluster.workgroup.id.x range <i32, 0, 16> : i32
  %11 = rocdl.cluster.workgroup.id.y range <i32, 0, 16> : i32
  %12 = rocdl.cluster.workgroup.id.z range <i32, 0, 16> : i32

  %13 = rocdl.workitem.id.x range <i32, 0, 64> : i32

  %14 = rocdl.wave.id : i32

  %15 = rocdl.wave.id range <i32, 32, 65> : i32

  %16 = rocdl.wavefrontsize : i32

  %17 = rocdl.wavefrontsize range <i32, 32, 65> : i32

  llvm.return %1 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_special_regs() -> i32 {
    %0 = rocdl.workitem.id.x : i32
    %1 = rocdl.workitem.id.y : i32
    %2 = rocdl.workitem.id.z : i32
    %3 = rocdl.workgroup.id.x : i32
    %4 = rocdl.workgroup.id.y : i32
    %5 = rocdl.workgroup.id.z : i32
    %6 = rocdl.cluster.id.x : i32
    %7 = rocdl.cluster.id.y : i32
    %8 = rocdl.cluster.id.z : i32
    %9 = rocdl.cluster.workgroup.id.x range <i32, 0, 16> : i32
    %10 = rocdl.cluster.workgroup.id.y range <i32, 0, 16> : i32
    %11 = rocdl.cluster.workgroup.id.z range <i32, 0, 16> : i32
    %12 = rocdl.workitem.id.x range <i32, 0, 64> : i32
    %13 = rocdl.wave.id : i32
    %14 = rocdl.wave.id range <i32, 32, 65> : i32
    %15 = rocdl.wavefrontsize : i32
    %16 = rocdl.wavefrontsize range <i32, 32, 65> : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl_special_regs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "rocdl.workitem.id.x"() : () -> i32
    %1 = "rocdl.workitem.id.y"() : () -> i32
    %2 = "rocdl.workitem.id.z"() : () -> i32
    %3 = "rocdl.workgroup.id.x"() : () -> i32
    %4 = "rocdl.workgroup.id.y"() : () -> i32
    %5 = "rocdl.workgroup.id.z"() : () -> i32
    %6 = "rocdl.cluster.id.x"() : () -> i32
    %7 = "rocdl.cluster.id.y"() : () -> i32
    %8 = "rocdl.cluster.id.z"() : () -> i32
    %9 = "rocdl.cluster.workgroup.id.x"() <{range = #llvm.constant_range<i32, 0, 16>}> : () -> i32
    %10 = "rocdl.cluster.workgroup.id.y"() <{range = #llvm.constant_range<i32, 0, 16>}> : () -> i32
    %11 = "rocdl.cluster.workgroup.id.z"() <{range = #llvm.constant_range<i32, 0, 16>}> : () -> i32
    %12 = "rocdl.workitem.id.x"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
    %13 = "rocdl.wave.id"() : () -> i32
    %14 = "rocdl.wave.id"() <{range = #llvm.constant_range<i32, 32, 65>}> : () -> i32
    %15 = "rocdl.wavefrontsize"() : () -> i32
    %16 = "rocdl.wavefrontsize"() <{range = #llvm.constant_range<i32, 32, 65>}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
