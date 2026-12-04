#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation uses a `tag` to uniquely identify an MLIR block in a
/// function. The same tag is used by `llvm.blockaddress` in order to compute
/// the target address.
///
/// A given function should have at most one `llvm.blocktag` operation with a
/// given `tag`. This operation cannot be used as a terminator.
///
/// Example:
///
/// ```mlir
/// llvm.func @f() -> !llvm.ptr {
///   %addr = llvm.blockaddress <function = @f, tag = <id = 1>> : !llvm.ptr
///   llvm.br ^bb1
/// ^bb1:
///   llvm.blocktag <id = 1>
///   llvm.return %addr : !llvm.ptr
/// }
/// ```
#[mlir::op(
    "llvm.blocktag",
    format = "$tag attr-dict"
)]
pub struct BlockTagOp<'a> {
    #[attr(dialect = "llvm.blocktag")]
    pub tag: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept blocktag_accept_0 {
            input: r#"llvm.func @blockaddr0() -> !llvm.ptr {
  %0 = llvm.blockaddress <function = @blockaddr0, tag = <id = 1>> : !llvm.ptr
  llvm.br ^bb1
^bb1:
  llvm.blocktag <id = 1>
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @blockaddr0() -> !llvm.ptr {
    %0 = llvm.blockaddress <function = @blockaddr0, tag = <id = 1>> : !llvm.ptr
    llvm.br ^bb1
  ^bb1:  // pred: ^bb0
    llvm.blocktag <id = 1>
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr ()>, linkage = #llvm.linkage<external>, sym_name = "blockaddr0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.blockaddress"() <{block_addr = #llvm.blockaddress<function = @blockaddr0, tag = <id = 1>>}> : () -> !llvm.ptr
    "llvm.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "llvm.blocktag"() <{tag = #llvm.blocktag<id = 1>}> : () -> ()
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blocktag_accept_1 {
            input: r#"func.func @func(%arg0 : i32) -> i32  {
  llvm.blocktag <id = 1>
  llvm.return %arg0 : i32
}

func.func @llvm_ret(%arg0 : i32) -> i32 {
  %res = call @func(%arg0) : (i32) -> (i32)
  return %res : i32
}
"#,
            custom: r#"module {
  func.func @func(%arg0: i32) -> i32 {
    llvm.blocktag <id = 1>
    llvm.return %arg0 : i32
  }
  func.func @llvm_ret(%arg0: i32) -> i32 {
    %0 = call @func(%arg0) : (i32) -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "func"}> ({
  ^bb0(%arg1: i32):
    "llvm.blocktag"() <{tag = #llvm.blocktag<id = 1>}> : () -> ()
    "llvm.return"(%arg1) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "llvm_ret"}> ({
  ^bb0(%arg0: i32):
    %0 = "func.call"(%arg0) <{callee = @func}> : (i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blocktag_accept_2 {
            input: r#"llvm.mlir.global private @g() {addr_space = 0 : i32, dso_local} : !llvm.ptr {
  %0 = llvm.blockaddress <function = @fn, tag = <id = 0>> : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func @fn() {
  llvm.br ^bb1
^bb1:
  llvm.blocktag <id = 0>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.global private @g() {addr_space = 0 : i32, dso_local} : !llvm.ptr {
    %0 = llvm.blockaddress <function = @fn, tag = <id = 0>> : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @fn() {
    llvm.br ^bb1
  ^bb1:  // pred: ^bb0
    llvm.blocktag <id = 0>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, dso_local, global_type = !llvm.ptr, linkage = #llvm.linkage<private>, sym_name = "g", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.blockaddress"() <{block_addr = #llvm.blockaddress<function = @fn, tag = <id = 0>>}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "fn", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "llvm.blocktag"() <{tag = #llvm.blocktag<id = 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
