#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.freeze",
    format = "$val attr-dict `:` type($val)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects()
)]
pub struct FreezeOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept freeze_accept_0 {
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
        accept freeze_accept_1 {
            input: r#"llvm.mlir.global external @global() {addr_space = 0 : i32} : !llvm.target<"spirv.DeviceEvent"> {
  %0 = llvm.mlir.zero : !llvm.target<"spirv.DeviceEvent">
  llvm.return %0 : !llvm.target<"spirv.DeviceEvent">
}

llvm.mlir.global internal @amdgcn_named_barrier() {addr_space = 3 : i32} : !llvm.target<"amdgcn.named.barrier", 0> {
  %0 = llvm.mlir.poison : !llvm.target<"amdgcn.named.barrier", 0>
  llvm.return %0 : !llvm.target<"amdgcn.named.barrier", 0>
}

llvm.func @func2() -> !llvm.target<"spirv.Event"> {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.poison : !llvm.target<"spirv.Event">
  %2 = llvm.alloca %0 x !llvm.target<"spirv.Event"> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  %3 = llvm.load %2 {alignment = 8 : i64} : !llvm.ptr -> !llvm.target<"spirv.Event">
  llvm.return %1 : !llvm.target<"spirv.Event">
}

llvm.func @func3() {
  %0 = llvm.mlir.zero : !llvm.target<"spirv.DeviceEvent">
  %1 = llvm.freeze %0 : !llvm.target<"spirv.DeviceEvent">
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.global external @global() {addr_space = 0 : i32} : !llvm.target<"spirv.DeviceEvent"> {
    %0 = llvm.mlir.zero : !llvm.target<"spirv.DeviceEvent">
    llvm.return %0 : !llvm.target<"spirv.DeviceEvent">
  }
  llvm.mlir.global internal @amdgcn_named_barrier() {addr_space = 3 : i32} : !llvm.target<"amdgcn.named.barrier", 0> {
    %0 = llvm.mlir.poison : !llvm.target<"amdgcn.named.barrier", 0>
    llvm.return %0 : !llvm.target<"amdgcn.named.barrier", 0>
  }
  llvm.func @func2() -> !llvm.target<"spirv.Event"> {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.poison : !llvm.target<"spirv.Event">
    %2 = llvm.alloca %0 x !llvm.target<"spirv.Event"> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %3 = llvm.load %2 {alignment = 8 : i64} : !llvm.ptr -> !llvm.target<"spirv.Event">
    llvm.return %1 : !llvm.target<"spirv.Event">
  }
  llvm.func @func3() {
    %0 = llvm.mlir.zero : !llvm.target<"spirv.DeviceEvent">
    %1 = llvm.freeze %0 : !llvm.target<"spirv.DeviceEvent">
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.target<"spirv.DeviceEvent">, linkage = #llvm.linkage<external>, sym_name = "global", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %7 = "llvm.mlir.zero"() : () -> !llvm.target<"spirv.DeviceEvent">
    "llvm.return"(%7) : (!llvm.target<"spirv.DeviceEvent">) -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 3 : i32, global_type = !llvm.target<"amdgcn.named.barrier", 0>, linkage = #llvm.linkage<internal>, sym_name = "amdgcn_named_barrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %6 = "llvm.mlir.poison"() : () -> !llvm.target<"amdgcn.named.barrier", 0>
    "llvm.return"(%6) : (!llvm.target<"amdgcn.named.barrier", 0>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<target<"spirv.Event"> ()>, linkage = #llvm.linkage<external>, sym_name = "func2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "llvm.mlir.poison"() : () -> !llvm.target<"spirv.Event">
    %4 = "llvm.alloca"(%2) <{alignment = 8 : i64, elem_type = !llvm.target<"spirv.Event">}> : (i32) -> !llvm.ptr
    %5 = "llvm.load"(%4) <{alignment = 8 : i64, ordering = 0 : i64}> : (!llvm.ptr) -> !llvm.target<"spirv.Event">
    "llvm.return"(%3) : (!llvm.target<"spirv.Event">) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.target<"spirv.DeviceEvent">
    %1 = "llvm.freeze"(%0) : (!llvm.target<"spirv.DeviceEvent">) -> !llvm.target<"spirv.DeviceEvent">
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
