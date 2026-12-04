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
    "rocdl.workitem.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects()
)]
pub struct ThreadIdXOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept workitem_id_x_accept_0 {
            input: r#"llvm.func @threadidx() -> i32 {
  %tid = rocdl.workitem.id.x : i32
  llvm.return %tid : i32
}

llvm.func @caller() -> i32 {
  %z = llvm.call @threadidx() : () -> (i32)
  llvm.return %z : i32
}
"#,
            custom: r#"module {
  llvm.func @threadidx() -> i32 {
    %0 = rocdl.workitem.id.x : i32
    llvm.return %0 : i32
  }
  llvm.func @caller() -> i32 {
    %0 = llvm.call @threadidx() : () -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "threadidx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "rocdl.workitem.id.x"() : () -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "caller", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @threadidx, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept workitem_id_x_cover_0 {
            input: r#"// Read the workitem id in the x dimension.
%0 = rocdl.workitem.id.x : i32

// Read with a known range constraint.
%1 = rocdl.workitem.id.x range <i32, 0, 64> : i32
"#,
            custom: r#"module {
  %0 = rocdl.workitem.id.x : i32
  %1 = rocdl.workitem.id.x range <i32, 0, 64> : i32
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "rocdl.workitem.id.x"() : () -> i32
  %1 = "rocdl.workitem.id.x"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
}) : () -> ()

"#,
        }
    }
}
