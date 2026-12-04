#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.linker_options`: Options to pass to the linker when the object file is linked
///
/// Pass the given options to the linker when the resulting object file is linked.
/// This is used extensively on Windows to determine the C runtime that the object
/// files should link against.
///
/// Examples:
/// ```mlir
/// // Link against the MSVC static threaded CRT.
/// llvm.linker_options ["/DEFAULTLIB:", "libcmt"]
///
/// // Link against aarch64 compiler-rt builtins
/// llvm.linker_options ["-l", "clang_rt.builtins-aarch64"]
/// ```
#[mlir::op(
    "llvm.linker_options",
    format = "$options attr-dict"
)]
pub struct LinkerOptionsOp<'a> {
    pub options: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept linker_options_accept_0 {
            input: r#"llvm.mlir.global linkonce @partially_zeroinit_aggregate() : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)> {
  %0 = llvm.mlir.zero : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)>
  %1 = llvm.mlir.constant(1 : i64) : i64
  %2 = llvm.insertvalue %1, %0[1] : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)>
  llvm.return %2 : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)>
}

llvm.func @zeroinit_complex_local_aggregate() {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x !llvm.array<1000 x !llvm.struct<(i32, !llvm.array<3 x !llvm.struct<(f64, vector<4 x !llvm.ptr>, !llvm.array<2 x ptr>)>>, !llvm.array<6 x ptr>)>> : (i64) -> !llvm.ptr

  %2 = llvm.mlir.zero : !llvm.array<1000 x !llvm.struct<(i32, !llvm.array<3 x !llvm.struct<(f64, vector<4 x !llvm.ptr>, !llvm.array<2 x ptr>)>>, !llvm.array<6 x ptr>)>>
  llvm.store %2, %1 : !llvm.array<1000 x !llvm.struct<(i32, !llvm.array<3 x !llvm.struct<(f64, vector<4 x !llvm.ptr>, !llvm.array<2 x ptr>)>>, !llvm.array<6 x ptr>)>>, !llvm.ptr

  llvm.return
}

llvm.linker_options ["/DEFAULTLIB:", "libcmt"]
llvm.linker_options ["/DEFAULTLIB:", "libcmtd"]
"#,
            custom: r#"module {
  llvm.mlir.global linkonce @partially_zeroinit_aggregate() {addr_space = 0 : i32} : !llvm.struct<(i32, i64, array<3 x i8>)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i32, i64, array<3 x i8>)>
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.insertvalue %1, %0[1] : !llvm.struct<(i32, i64, array<3 x i8>)> 
    llvm.return %2 : !llvm.struct<(i32, i64, array<3 x i8>)>
  }
  llvm.func @zeroinit_complex_local_aggregate() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>> : (i64) -> !llvm.ptr
    %2 = llvm.mlir.zero : !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>
    llvm.store %2, %1 : !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>, !llvm.ptr
    llvm.return
  }
  llvm.linker_options ["/DEFAULTLIB:", "libcmt"]
  llvm.linker_options ["/DEFAULTLIB:", "libcmtd"]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.struct<(i32, i64, array<3 x i8>)>, linkage = #llvm.linkage<linkonce>, sym_name = "partially_zeroinit_aggregate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %3 = "llvm.mlir.zero"() : () -> !llvm.struct<(i32, i64, array<3 x i8>)>
    %4 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %5 = "llvm.insertvalue"(%3, %4) <{position = array<i64: 1>}> : (!llvm.struct<(i32, i64, array<3 x i8>)>, i64) -> !llvm.struct<(i32, i64, array<3 x i8>)>
    "llvm.return"(%5) : (!llvm.struct<(i32, i64, array<3 x i8>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "zeroinit_complex_local_aggregate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>}> : (i64) -> !llvm.ptr
    %2 = "llvm.mlir.zero"() : () -> !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>
    "llvm.store"(%2, %1) <{ordering = 0 : i64}> : (!llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.linker_options"() <{options = ["/DEFAULTLIB:", "libcmt"]}> : () -> ()
  "llvm.linker_options"() <{options = ["/DEFAULTLIB:", "libcmtd"]}> : () -> ()
}) : () -> ()

"#,
        }
    }
}
