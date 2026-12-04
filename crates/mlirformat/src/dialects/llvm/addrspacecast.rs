#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.addrspacecast",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ]),
        "res" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ])
    )
)]
pub struct AddrSpaceCastOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept addrspacecast_accept_0 {
            input: r#"llvm.func @fold_addrcast(%x : !llvm.ptr) -> !llvm.ptr {
  %c = llvm.addrspacecast %x : !llvm.ptr to !llvm.ptr
  llvm.return %c : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_addrcast(%arg0: !llvm.ptr) -> !llvm.ptr {
    %0 = llvm.addrspacecast %arg0 : !llvm.ptr to !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_addrcast", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.addrspacecast"(%arg0) : (!llvm.ptr) -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept addrspacecast_accept_1 {
            input: r#"llvm.func @fold_addrcast2(%x : !llvm.ptr) -> !llvm.ptr {
  %c = llvm.addrspacecast %x : !llvm.ptr to !llvm.ptr<5>
  %d = llvm.addrspacecast %c : !llvm.ptr<5> to !llvm.ptr
  llvm.return %d : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_addrcast2(%arg0: !llvm.ptr) -> !llvm.ptr {
    %0 = llvm.addrspacecast %arg0 : !llvm.ptr to !llvm.ptr<5>
    %1 = llvm.addrspacecast %0 : !llvm.ptr<5> to !llvm.ptr
    llvm.return %1 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_addrcast2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.addrspacecast"(%arg0) : (!llvm.ptr) -> !llvm.ptr<5>
    %1 = "llvm.addrspacecast"(%0) : (!llvm.ptr<5>) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept addrspacecast_accept_2 {
            input: r#"llvm.mlir.global external @v1(0 : i32) : i32
llvm.mlir.alias external @a3 : i32 {
  %0 = llvm.mlir.addressof @v1 : !llvm.ptr
  %1 = llvm.addrspacecast %0 : !llvm.ptr to !llvm.ptr<2>
  llvm.return %1 : !llvm.ptr<2>
}
"#,
            custom: r#"module {
  llvm.mlir.global external @v1(0 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external @a3 : i32 {
    %0 = llvm.mlir.addressof @v1 : !llvm.ptr
    %1 = llvm.addrspacecast %0 : !llvm.ptr to !llvm.ptr<2>
    llvm.return %1 : !llvm.ptr<2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "v1", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = i32, linkage = #llvm.linkage<external>, sym_name = "a3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @v1}> : () -> !llvm.ptr
    %1 = "llvm.addrspacecast"(%0) : (!llvm.ptr) -> !llvm.ptr<2>
    "llvm.return"(%1) : (!llvm.ptr<2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
