//! memref / func → llvm 的端到端用例（地址空间、无秩 memref、bare-ptr、C 包装函数、变参）：跑
//! `finalize-memref-to-llvm`、`convert-func-to-llvm`、`reconcile-unrealized-casts`。
//! 期望取自 mlir-opt（23.1.5）同样管线的输出：函数签名逐个对照，关键 op 核对出现。

use alloc::string::String;

use mlircontext::Context;
use mlirformat::dialects::{arith, builtin, func, llvm, memref};
use mlirformat::Dialects;
use moremath::ThreadSingle;

use super::{FuncToLlvm, LlvmTypes, MemRefToLlvm, ReconcileUnrealizedCasts};
use crate::{Pass, PassCx};

fn lower(src: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(builtin::BuiltinDialect::all());
    ds.add(func::FuncDialect::all());
    ds.add(llvm::LlvmDialect::all());
    ds.add(memref::MemrefDialect::all());
    ds.add(arith::ArithDialect::all());
    let mut ctx = Context::new();
    ds.declare_traits(&mut ctx);
    let mut ssa = ds.parse(&ctx, src, &ThreadSingle).unwrap();
    let top = ssa.first_op(ssa.top()).unwrap();
    let cx = PassCx::new(&ctx, &ds);
    let t = LlvmTypes::default();
    MemRefToLlvm::new(t).run(cx, &mut ssa, top, &ThreadSingle).unwrap();
    FuncToLlvm::new(t).run(cx, &mut ssa, top, &ThreadSingle).unwrap();
    ReconcileUnrealizedCasts::new().run(cx, &mut ssa, top, &ThreadSingle).unwrap();
    ds.print(&ctx, &ssa, false, &ThreadSingle)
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
    let unranked = "!llvm.struct<(i64, ptr)>";
    sig(&out, "msc", "!llvm.func<!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> (!llvm.ptr<1>, !llvm.ptr<1>, i64, i64, i64)>", "external");
    sig(&out, "umsc", &alloc::format!("!llvm.func<{unranked} (i64, !llvm.ptr)>"), "external");
    sig(&out, "u", "!llvm.func<i64 (!llvm.ptr, !llvm.ptr, i64, i64, i64, i64)>", "external");
    sig(&out, "callu", &alloc::format!("!llvm.func<{unranked} (i64, !llvm.ptr)>"), "external");
    sig(&out, "resh", &alloc::format!("!llvm.func<{unranked} (!llvm.ptr, !llvm.ptr, i64, i64, i64, !llvm.ptr, !llvm.ptr, i64, i64, i64)>"), "external");
    sig(&out, "alloc1", "!llvm.func<!llvm.struct<(ptr<3>, ptr<3>, i64, array<1 x i64>, array<1 x i64>)> ()>", "external");
    sig(&out, "copyu", "!llvm.func<void (i64, !llvm.ptr, !llvm.ptr, !llvm.ptr, i64, i64, i64)>", "external");
    for name in ["malloc", "free", "memrefCopy"] {
        has(&out, &alloc::format!("sym_name = \"{name}\""));
    }
    assert_eq!(out.matches(": !llvm.ptr<1> to !llvm.ptr").count(), 4, "有秩、无秩的 memory_space_cast 各两个指针\n{out}");
    has(&out, ": !llvm.ptr to !llvm.ptr<3>");
    has(&out, "rawConstantIndices = array<i32: 0, 2>");
    has(&out, "rawConstantIndices = array<i32: 0, 3>");
    has(&out, "<{predicate = 5 : i64}>");
    has(&out, "\"llvm.intr.memcpy\"");
}

/// bare-ptr 调用约定、`llvm.emit_c_interface`（定义与声明）、`func.varargs`
#[test]
fn calling_conventions() {
    let out = lower(FUNC);
    sig(&out, "bare", "!llvm.func<!llvm.ptr (!llvm.ptr, f32)>", "external");
    sig(&out, "cdef", "!llvm.func<!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> (!llvm.ptr, !llvm.ptr, i64, i64, i64, i32)>", "external");
    sig(&out, "_mlir_ciface_cdef", "!llvm.func<void (!llvm.ptr, !llvm.ptr, i32)>", "external");
    sig(&out, "cdef2", "!llvm.func<i32 (i32)>", "external");
    sig(&out, "_mlir_ciface_cdef2", "!llvm.func<i32 (i32)>", "external");
    sig(&out, "cdecl", "!llvm.func<!llvm.struct<(i32, i32)> (i64, !llvm.ptr, i64)>", "private");
    sig(&out, "_mlir_ciface_cdecl", "!llvm.func<void (!llvm.ptr, !llvm.ptr, i64)>", "external");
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
