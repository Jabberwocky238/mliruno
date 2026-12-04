#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.dso_local_equivalent`: Creates a LLVM dso_local_equivalent ptr
///
/// Creates an SSA value containing a pointer to a global value (function or
/// alias to function). It represents a function which is functionally
/// equivalent to a given function, but is always defined in the current
/// linkage unit. The target function may not have `extern_weak` linkage.
///
/// Examples:
///
/// ```mlir
/// llvm.mlir.global external constant @const() : i64 {
///   %0 = llvm.mlir.addressof @const : !llvm.ptr
///   %1 = llvm.ptrtoint %0 : !llvm.ptr to i64
///   %2 = llvm.dso_local_equivalent @func : !llvm.ptr
///   %4 = llvm.ptrtoint %2 : !llvm.ptr to i64
///   llvm.return %4 : i64
/// }
/// ```
#[mlir::op(
    "llvm.dso_local_equivalent",
    format = "$function_name attr-dict `:` qualified(type($res))",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("function_name" = C::FlatSymbolRef),
    types("res" = Tp::Dialect("llvm.ptr"))
)]
pub struct DSOLocalEquivalentOp<'a> {
    pub function_name: Attribute<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dso_local_equivalent_accept_0 {
            input: r#"llvm.func @extern_func() -> i32
llvm.func @call_extern_func() {
  %0 = llvm.dso_local_equivalent @extern_func : !llvm.ptr
  %1 = llvm.call %0() : !llvm.ptr, () -> (i32 {llvm.noundef})
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @extern_func() -> i32
  llvm.func @call_extern_func() {
    %0 = llvm.dso_local_equivalent @extern_func : !llvm.ptr
    %1 = llvm.call %0() : !llvm.ptr, () -> (i32 {llvm.noundef})
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "extern_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "call_extern_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.dso_local_equivalent"() <{function_name = @extern_func}> : () -> !llvm.ptr
    %1 = "llvm.call"(%0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>, res_attrs = [{llvm.noundef}]}> : (!llvm.ptr) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dso_local_equivalent_accept_1 {
            input: r#"llvm.func @dso_local_equivalent_select(%arg: i1) -> !llvm.ptr {
  %0 = llvm.dso_local_equivalent @yay : !llvm.ptr
  %1 = llvm.dso_local_equivalent @yay : !llvm.ptr
  %2 = arith.select %arg, %0, %1 : !llvm.ptr
  llvm.return %2 : !llvm.ptr
}

llvm.func @yay()
"#,
            custom: r#"module {
  llvm.func @dso_local_equivalent_select(%arg0: i1) -> !llvm.ptr {
    %0 = llvm.dso_local_equivalent @yay : !llvm.ptr
    %1 = llvm.dso_local_equivalent @yay : !llvm.ptr
    %2 = arith.select %arg0, %0, %1 : !llvm.ptr
    llvm.return %2 : !llvm.ptr
  }
  llvm.func @yay()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (i1)>, linkage = #llvm.linkage<external>, sym_name = "dso_local_equivalent_select", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    %0 = "llvm.dso_local_equivalent"() <{function_name = @yay}> : () -> !llvm.ptr
    %1 = "llvm.dso_local_equivalent"() <{function_name = @yay}> : () -> !llvm.ptr
    %2 = "arith.select"(%arg0, %0, %1) : (i1, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "llvm.return"(%2) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "yay", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dso_local_equivalent_accept_2 {
            input: r#"llvm.mlir.alias external @alias_func : !llvm.func<void ()> {
  %0 = llvm.mlir.addressof @aliasee_func : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}
llvm.func @aliasee_func() {
  llvm.return
}
llvm.func @call_alias_func() {
  %0 = llvm.dso_local_equivalent @alias_func : !llvm.ptr
  llvm.call %0() : !llvm.ptr, () -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.alias external @alias_func : !llvm.func<void ()> {
    %0 = llvm.mlir.addressof @aliasee_func : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @aliasee_func() {
    llvm.return
  }
  llvm.func @call_alias_func() {
    %0 = llvm.dso_local_equivalent @alias_func : !llvm.ptr
    llvm.call %0() : !llvm.ptr, () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.alias"() <{alias_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "alias_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "llvm.mlir.addressof"() <{global_name = @aliasee_func}> : () -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "aliasee_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "call_alias_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.dso_local_equivalent"() <{function_name = @alias_func}> : () -> !llvm.ptr
    "llvm.call"(%0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
