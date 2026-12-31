//! memref / func → llvm 的端到端用例（地址空间、无秩 memref、bare-ptr、C 包装函数、变参）：跑
//! `finalize-memref-to-llvm`、`convert-func-to-llvm`、`reconcile-unrealized-casts`。
//! 期望取自 mlir-opt（23.1.5）同样管线的输出：函数签名逐个对照，关键 op 核对出现。

use mlircontext::StaticSingleAssignment;
use alloc::string::String;

use mlircontext::Context;
use mlirformat::dialects::{arith, builtin, func, llvm, memref};
use mlirformat::Dialects;

use super::{FuncToLlvm, LlvmTypes, MemRefToLlvm, ReconcileUnrealizedCasts};
use crate::analysis::Shared;
use crate::{Behaviors, Pass};

fn lower(src: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(builtin::BuiltinDialect::all());
    ds.add(func::FuncDialect::all());
    ds.add(llvm::LlvmDialect::all());
    ds.add(memref::MemrefDialect::all());
    ds.add(arith::ArithDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).first_op().unwrap();
    let b = Behaviors::upstream(&ds);
    let (exec, t) = (&crate::test_exec(), LlvmTypes::default());
    Shared::over(&mut ssa, &ds, &b, |rw| {
        MemRefToLlvm::new(t).run(exec, rw, top).unwrap();
        FuncToLlvm::new(t).run(exec, rw, top).unwrap();
        ReconcileUnrealizedCasts::new().run(exec, rw, top).unwrap();
    });
    ds.print((&crate::test_exec(), &ctx), &ssa, true)
}

/// `name` 的函数类型与链接
fn sig(out: &str, name: &str, ty: &str, linkage: &str) {
    let want = alloc::format!("function_type = {ty}, linkage = #llvm.linkage<{linkage}>, sym_name = \"{name}\"");
    assert!(out.contains(&want), "缺少 {want}\n{out}");
}

fn has(out: &str, s: &str) {
    assert!(out.contains(s), "缺少 `{s}`\n{out}");
}

/// 地址空间（`ptr<N>`、`addrspacecast`）与无秩 memref（cast / rank / dim / dealloc / reinterpret_cast /
/// memory_space_cast / reshape / copy、参数 / 返回 / 调用结果的描述符复制）
#[test]
fn memory_space_and_unranked() {
    let out = lower(MEMREF);
    let unranked = "struct<(i64, ptr)>";
    sig(&out, "msc", "!llvm.func<struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> (ptr<1>, ptr<1>, i64, i64, i64)>", "external");
    sig(&out, "umsc", &alloc::format!("!llvm.func<{unranked} (i64, ptr)>"), "external");
    sig(&out, "u", "!llvm.func<i64 (ptr, ptr, i64, i64, i64, i64)>", "external");
    sig(&out, "callu", &alloc::format!("!llvm.func<{unranked} (i64, ptr)>"), "external");
    sig(&out, "resh", &alloc::format!("!llvm.func<{unranked} (ptr, ptr, i64, i64, i64, ptr, ptr, i64, i64, i64)>"), "external");
    sig(&out, "alloc1", "!llvm.func<struct<(ptr<3>, ptr<3>, i64, array<1 x i64>, array<1 x i64>)> ()>", "external");
    sig(&out, "copyu", "!llvm.func<void (i64, ptr, ptr, ptr, i64, i64, i64)>", "external");
    for name in ["malloc", "free", "memrefCopy"] {
        has(&out, &alloc::format!("sym_name = \"{name}\""));
    }
    assert_eq!(out.matches(": (!llvm.ptr<1>) -> !llvm.ptr\n").count(), 4, "有秩、无秩的 memory_space_cast 各两个指针\n{out}");
    has(&out, ": (!llvm.ptr) -> !llvm.ptr<3>");
    has(&out, "rawConstantIndices = array<i32: 0, 2>");
    has(&out, "rawConstantIndices = array<i32: 0, 3>");
    has(&out, "<{predicate = 5 : i64}>");
    has(&out, "\"llvm.intr.memcpy\"");
}

/// bare-ptr 调用约定、`llvm.emit_c_interface`（定义与声明）、`func.varargs`
#[test]
fn calling_conventions() {
    let out = lower(FUNC);
    sig(&out, "bare", "!llvm.func<ptr (ptr, f32)>", "external");
    sig(&out, "cdef", "!llvm.func<struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> (ptr, ptr, i64, i64, i64, i32)>", "external");
    sig(&out, "_mlir_ciface_cdef", "!llvm.func<void (ptr, ptr, i32)>", "external");
    sig(&out, "cdef2", "!llvm.func<i32 (i32)>", "external");
    sig(&out, "_mlir_ciface_cdef2", "!llvm.func<i32 (i32)>", "external");
    sig(&out, "cdecl", "!llvm.func<struct<(i32, i32)> (i64, ptr, i64)>", "private");
    sig(&out, "_mlir_ciface_cdecl", "!llvm.func<void (ptr, ptr, i64)>", "external");
    sig(&out, "va", "!llvm.func<void (i32, ...)>", "external");
    has(&out, "callee = @_mlir_ciface_cdecl");
    has(&out, "callee = @cdef,");
}

const MEMREF: &str = r#"module {
  func.func @msc(%m: memref<4xf32, 1>) -> memref<4xf32> {
    %r = memref.memory_space_cast %m : memref<4xf32, 1> to memref<4xf32>
    return %r : memref<4xf32>
  }
  func.func @umsc(%m: memref<*xf32, 1>) -> memref<*xf32> {
    %r = memref.memory_space_cast %m : memref<*xf32, 1> to memref<*xf32>
    return %r : memref<*xf32>
  }
  func.func @u(%m: memref<4xf32>, %i: index) -> index {
    %u = memref.cast %m : memref<4xf32> to memref<*xf32>
    %r = memref.rank %u : memref<*xf32>
    %d = memref.dim %u, %i : memref<*xf32>
    %b = memref.cast %u : memref<*xf32> to memref<4xf32>
    %p = memref.extract_aligned_pointer_as_index %u : memref<*xf32> -> index
    %c = memref.reinterpret_cast %u to offset: [0], sizes: [2], strides: [1] : memref<*xf32> to memref<2xf32>
    memref.dealloc %u : memref<*xf32>
    return %d : index
  }
  func.func @callu(%u: memref<*xf32>) -> memref<*xf32> {
    %r = call @umsc2(%u) : (memref<*xf32>) -> memref<*xf32>
    return %r : memref<*xf32>
  }
  func.func private @umsc2(memref<*xf32>) -> memref<*xf32>
  func.func @resh(%m: memref<8xf32>, %s: memref<?xindex>) -> memref<*xf32> {
    %r = memref.reshape %m(%s) : (memref<8xf32>, memref<?xindex>) -> memref<*xf32>
    return %r : memref<*xf32>
  }
  func.func @alloc1() -> memref<4xf32, 3> {
    %a = memref.alloc() : memref<4xf32, 3>
    %b = memref.alloca() : memref<4xf32, 3>
    return %a : memref<4xf32, 3>
  }
  func.func @copyu(%a: memref<*xf32>, %b: memref<4xf32>) {
    memref.copy %a, %b : memref<*xf32> to memref<4xf32>
    return
  }
}"#;

const FUNC: &str = r#"module {
  func.func @bare(%m: memref<4x2xf32>, %x: f32) -> memref<4x2xf32> attributes {llvm.bareptr} {
    %r = call @bare(%m, %x) : (memref<4x2xf32>, f32) -> memref<4x2xf32>
    return %r : memref<4x2xf32>
  }
  func.func @cdef(%m: memref<?xf32>, %x: i32) -> (memref<?xf32>) attributes {llvm.emit_c_interface} {
    return %m : memref<?xf32>
  }
  func.func @cdef2(%x: i32) -> i32 attributes {llvm.emit_c_interface} {
    return %x : i32
  }
  func.func private @cdecl(memref<*xf32>, i64) -> (i32, i32) attributes {llvm.emit_c_interface}
  func.func private @va(i32) attributes {func.varargs = true}
}"#;

/// 指针位宽：`convert-func-to-llvm` 取模块上 `llvm.data_layout` 的 `p:32`（无秩描述符复制时 2·4 + (1+2·rank)·8 字节）；
/// `dlti.dl_spec` 不影响它（同 mlir-opt）
#[test]
fn pointer_width_from_llvm_data_layout() {
    let body = r#"{
  func.func private @g(memref<*xf32>) -> memref<*xf32>
  func.func @f(%u: memref<*xf32>) -> memref<*xf32> {
    %r = call @g(%u) : (memref<*xf32>) -> memref<*xf32>
    return %r : memref<*xf32>
  }
}"#;
    let size = |out: &str, n: i64| out.matches(&alloc::format!("\"llvm.mlir.constant\"() <{{value = {n} : index}}> : () -> i64")).count();
    let out = lower(&alloc::format!("module attributes {{llvm.data_layout = \"e-p:32:32-i64:64\"}} {body}"));
    assert_eq!(size(&out, 4), 2, "调用结果、返回值各复制一次，指针 4 字节
{out}");
    let out = lower(&alloc::format!("module attributes {{dlti.dl_spec = #dlti.dl_spec<!llvm.ptr = dense<32> : vector<4xi64>>}} {body}"));
    assert_eq!(size(&out, 4), 0, "dl_spec 不改指针位宽
{out}");
}

/// `llvm.byval` / `llvm.byref`：转不成指针的参数改成 `!llvm.ptr`，函数体开头（memref 描述符拼装之后）`llvm.load`
/// 出原值；byval / byref / sret / inalloca 里的类型一并转换；本来就是指针的不动
#[test]
fn byval_byref_arguments() {
    let out = lower(
        r#"module {
  func.func @bv(%a: index {llvm.byval = index, llvm.noundef}, %p: !llvm.ptr {llvm.byval = index}, %s: memref<2xf32>) -> index {
    %c = memref.dim %s, %a : memref<2xf32>
    %r = arith.addi %a, %c : index
    return %r : index
  }
  func.func private @ext(index {llvm.byval = index}, !llvm.ptr {llvm.sret = index, llvm.inalloca = index})
  func.func @idx(%i: index {llvm.byref = index}, %j: index {llvm.byval = index}) -> index {
    return %j : index
  }
}"#,
    );
    sig(&out, "bv", "!llvm.func<i64 (ptr, ptr, ptr, ptr, i64, i64, i64)>", "external");
    sig(&out, "ext", "!llvm.func<void (ptr, ptr)>", "external");
    sig(&out, "idx", "!llvm.func<i64 (ptr, ptr)>", "external");
    has(&out, "{llvm.byval = i64, llvm.noundef}");
    has(&out, "{llvm.sret = i64, llvm.inalloca = i64}");
    has(&out, "{llvm.byref = i64}");
    assert_eq!(out.matches("= \"llvm.load\"(%arg").count(), 3, "bv 的 %a、idx 的两个参数各读一次\n{out}");
    assert!(!out.contains("= index"), "参数属性里的类型都转掉了\n{out}");
}

/// 元素个数放不进 i64：不崩，总数是 `poison`（同上游 `@alloca_huge`）；放得下的照常是常量
#[test]
fn element_count_overflow_is_poison() {
    let count = |ty: &str| {
        let out = lower(&alloc::format!("module {{\nfunc.func @f() {{\n%0 = memref.alloca() : {ty}\nreturn\n}}\n}}"));
        let i = out.lines().position(|l| l.contains("llvm.alloca")).unwrap_or_else(|| panic!("{out}"));
        let n = out.lines().nth(i).unwrap().split(['(', ')']).nth(1).unwrap();
        String::from(out.lines().find(|l| l.trim_start().starts_with(&alloc::format!("{n} ="))).unwrap())
    };
    let huge = count("memref<9223372036854775807x3xi32>");
    assert!(huge.contains("llvm.mlir.poison"), "{huge}");
    let small = count("memref<5x3xi32>");
    assert!(small.contains("llvm.mlir.constant") && small.contains("15"), "{small}");
}
