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
#[mlir::op("rocdl.cluster.workgroup.id.z", format = "(`range` $range^)? attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ClusterWorkgroupIdZOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_workgroup_id_z_written {
            input: r#"func.func @f() {
  %r = "rocdl.cluster.workgroup.id.z"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = rocdl.cluster.workgroup.id.z : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "rocdl.cluster.workgroup.id.z"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
