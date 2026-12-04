#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.fence",
    format = "(`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict",
    ods(
        "ordering" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2,
                4,
                5,
                6,
                7
            ])
        },
        "syncscope" = C::Str
    )
)]
pub struct FenceOp<'a> {
    #[attr(int = "i64")]
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_accept_0 {
            input: r#"#mmra_tag = #llvm.mmra_tag<"foo":"bar">

llvm.func @native(%x: !llvm.ptr, %y: !llvm.ptr) {
  %0 = llvm.load %x {llvm.mmra = #mmra_tag} : !llvm.ptr -> i32
  llvm.fence syncscope("workgroup-one-as") release
    {llvm.mmra = [#llvm.mmra_tag<"amdgpu-synchronize-as":"local">, #mmra_tag]}
  llvm.store %0, %y {llvm.mmra = []} : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"foo":"bar">
#mmra_tag1 = #llvm.mmra_tag<"amdgpu-synchronize-as":"local">
module {
  llvm.func @native(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg0 {llvm.mmra = #mmra_tag} : !llvm.ptr -> i32
    llvm.fence syncscope("workgroup-one-as") release {llvm.mmra = [#mmra_tag1, #mmra_tag]}
    llvm.store %0, %arg1 {llvm.mmra = []} : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"foo":"bar">
#mmra_tag1 = #llvm.mmra_tag<"amdgpu-synchronize-as":"local">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "native", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64}> {llvm.mmra = #mmra_tag} : (!llvm.ptr) -> i32
    "llvm.fence"() <{ordering = 5 : i64, syncscope = "workgroup-one-as"}> {llvm.mmra = [#mmra_tag1, #mmra_tag]} : () -> ()
    "llvm.store"(%0, %arg1) <{ordering = 0 : i64}> {llvm.mmra = []} : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fence_accept_1 {
            input: r#"#mmra_tag = #llvm.mmra_tag<"foo":"bar">

llvm.func @native(%x: !llvm.ptr, %y: !llvm.ptr) {
  %0 = llvm.load %x {llvm.mmra = #mmra_tag} : !llvm.ptr -> i32
  llvm.fence syncscope("workgroup-one-as") release
    {llvm.mmra = [#llvm.mmra_tag<"amdgpu-synchronize-as":"local">, #mmra_tag]}
  llvm.store %0, %y {llvm.mmra = #llvm.mmra_tag<"foo":"bar">} : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"foo":"bar">
#mmra_tag1 = #llvm.mmra_tag<"amdgpu-synchronize-as":"local">
module {
  llvm.func @native(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg0 {llvm.mmra = #mmra_tag} : !llvm.ptr -> i32
    llvm.fence syncscope("workgroup-one-as") release {llvm.mmra = [#mmra_tag1, #mmra_tag]}
    llvm.store %0, %arg1 {llvm.mmra = #mmra_tag} : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"foo":"bar">
#mmra_tag1 = #llvm.mmra_tag<"amdgpu-synchronize-as":"local">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "native", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64}> {llvm.mmra = #mmra_tag} : (!llvm.ptr) -> i32
    "llvm.fence"() <{ordering = 5 : i64, syncscope = "workgroup-one-as"}> {llvm.mmra = [#mmra_tag1, #mmra_tag]} : () -> ()
    "llvm.store"(%0, %arg1) <{ordering = 0 : i64}> {llvm.mmra = #mmra_tag} : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fence_accept_2 {
            input: r#"llvm.func @callFreezeOp(%x : i32) {
  %0 = llvm.freeze %x : i32
  %1 = llvm.mlir.undef : i32
  %2 = llvm.freeze %1 : i32
  %3 = llvm.mlir.poison : i32
  %4 = llvm.freeze %3 : i32
  llvm.return
}

llvm.func @freezeUsed(%x : i32) -> i64 {
  %frozen = llvm.freeze %x : i32
  %ext = llvm.sext %frozen : i32 to i64
  llvm.return %ext : i64
}

llvm.func @boolConstArg() -> i1 {
  %0 = llvm.mlir.constant(true) : i1
  %1 = llvm.mlir.constant(false) : i1
  %2 = llvm.and %0, %1 : i1
  llvm.return %2 : i1
}

llvm.func @callFenceInst() {
  llvm.fence syncscope("agent") release
  llvm.fence release
  llvm.fence syncscope("") release
  llvm.return
}

llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @callFreezeOp(%arg0: i32) {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.mlir.undef : i32
    %2 = llvm.freeze %1 : i32
    %3 = llvm.mlir.poison : i32
    %4 = llvm.freeze %3 : i32
    llvm.return
  }
  llvm.func @freezeUsed(%arg0: i32) -> i64 {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.sext %0 : i32 to i64
    llvm.return %1 : i64
  }
  llvm.func @boolConstArg() -> i1 {
    %0 = llvm.mlir.constant(true) : i1
    %1 = llvm.mlir.constant(false) : i1
    %2 = llvm.and %0, %1 : i1
    llvm.return %2 : i1
  }
  llvm.func @callFenceInst() {
    llvm.fence syncscope("agent") release
    llvm.fence release
    llvm.fence syncscope("") release
    llvm.return
  }
  llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "callFreezeOp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    %5 = "llvm.freeze"(%arg1) : (i32) -> i32
    %6 = "llvm.mlir.undef"() : () -> i32
    %7 = "llvm.freeze"(%6) : (i32) -> i32
    %8 = "llvm.mlir.poison"() : () -> i32
    %9 = "llvm.freeze"(%8) : (i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i32)>, linkage = #llvm.linkage<external>, sym_name = "freezeUsed", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %3 = "llvm.freeze"(%arg0) : (i32) -> i32
    %4 = "llvm.sext"(%3) : (i32) -> i64
    "llvm.return"(%4) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "boolConstArg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %1 = "llvm.mlir.constant"() <{value = false}> : () -> i1
    %2 = "llvm.and"(%0, %1) : (i1, i1) -> i1
    "llvm.return"(%2) : (i1) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "callFenceInst", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.fence"() <{ordering = 5 : i64, syncscope = "agent"}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64, syncscope = ""}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]], sym_name = "passthrough", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
