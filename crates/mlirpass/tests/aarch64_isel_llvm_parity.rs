//! aarch64 选指令与 LLVM 对齐的几处：带序读写用 `ldar` / `stlr`、下标乘加合成 `madd`、分配后的拷贝用 `mov`。
#![cfg(feature = "dialect-aarch64")]

use mlircontext::StaticSingleAssignment;
use mlircontext::{Context, OpId};
use mlirformat::{dialect, Dialects};
use mlirpass::{Aarch64PostRa, Aarch64RegAlloc, Behaviors, LlvmToAarch64, PassCx, PassManager};

/// 函数体 `body` 选指令、分配、收尾，打印成汇编
fn asm(sig: &str, body: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let src = format!("module {{\n  llvm.func @f{sig} {{\n{body}  }}\n}}\n");
    let mut cfg = ds.parse((&exec, &ctx), &src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToAarch64::new()).add(Aarch64RegAlloc::new()).add(Aarch64PostRa::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let tops: Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
    let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
    ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).unwrap()
}

fn load(order: &str, ty: &str) -> String {
    asm(&format!("(%p: !llvm.ptr) -> {ty}"), &format!("    %x = llvm.load %p {order} {{alignment = 8 : i64}} : !llvm.ptr -> {ty}\n    llvm.return %x : {ty}\n"))
}

fn store(order: &str, ty: &str) -> String {
    asm(&format!("(%p: !llvm.ptr, %v: {ty})"), &format!("    llvm.store %v, %p {order} {{alignment = 8 : i64}} : {ty}, !llvm.ptr\n    llvm.return\n"))
}

/// 正例：acquire / seq_cst 的读、release / seq_cst 的写各一条，不出屏障
#[test]
fn ordered_access_uses_ldar_stlr() {
    for (ty, l, s) in [("i8", "ldarb w", "stlrb w"), ("i16", "ldarh w", "stlrh w"), ("i32", "ldar w", "stlr w"), ("i64", "ldar x", "stlr x")] {
        for o in ["atomic acquire", "atomic seq_cst"] {
            let out = load(o, ty);
            assert!(out.contains(l) && !out.contains("dmb"), "{ty} {o}: {out}");
        }
        for o in ["atomic release", "atomic seq_cst"] {
            let out = store(o, ty);
            assert!(out.contains(s) && !out.contains("dmb"), "{ty} {o}: {out}");
        }
    }
}

/// 反例：monotonic 是普通读写
#[test]
fn monotonic_access_is_plain() {
    let (l, s) = (load("atomic monotonic", "i64"), store("atomic monotonic", "i64"));
    assert!(l.contains("ldr x") && !l.contains("ldar") && !l.contains("dmb"), "{l}");
    assert!(s.contains("str x") && !s.contains("stlr") && !s.contains("dmb"), "{s}");
}

fn index(n: usize) -> String {
    asm("(%p: !llvm.ptr, %i: i64) -> !llvm.ptr", &format!("    %q = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<{n} x i8>\n    llvm.return %q : !llvm.ptr\n"))
}

/// 正例：元素 88 字节（拆不成一次移位加减）：`madd`
#[test]
fn index_by_odd_size_uses_madd() {
    let out = index(88);
    assert!(out.contains("madd") && !out.contains("mul "), "{out}");
}

/// 反例：元素 24 字节以外能拆的（17 = 16 + 1）不用乘法
#[test]
fn index_by_power_plus_one_uses_shift() {
    let out = index(17);
    assert!(!out.contains("madd") && !out.contains("mul"), "{out}");
}

/// 正例：寄存器拷贝是 `mov`，不是 `add #0`
#[test]
fn copy_is_mov() {
    let out = asm("(%a: i64, %b: i64) -> i64", "    llvm.return %b : i64\n");
    assert!(out.contains("mov x0, x1") && !out.contains("#0"), "{out}");
}

/// 反例：从 sp 拷贝只能用 `add`（`orr` 的 31 号是零寄存器）
#[test]
fn copy_from_sp_stays_add() {
    let out = asm(
        "(%v: i64) -> !llvm.ptr",
        "    %n = llvm.mlir.constant(1 : i64) : i64\n    %a = llvm.alloca %n x i64 {alignment = 8 : i64} : (i64) -> !llvm.ptr\n    llvm.store %v, %a : i64, !llvm.ptr\n    llvm.return %a : !llvm.ptr\n",
    );
    assert!(!out.contains("orr") && !out.contains("xzr"), "{out}");
}

/// 一个 `elem` 的栈槽，地址返回出去
fn slot(elem: &str) -> String {
    format!("    %n = llvm.mlir.constant(1 : i64) : i64\n    %a = llvm.alloca %n x {elem} {{alignment = 1 : i64}} : (i64) -> !llvm.ptr\n    llvm.return %a : !llvm.ptr\n")
}

/// 正例：没提升掉的向量槽（SROA 分出来的）也能放进帧里
#[test]
fn vector_slot_gets_a_frame_object() {
    let out = asm("() -> !llvm.ptr", &slot("vector<16xi8>"));
    assert!(out.contains("sub sp, sp, #16"), "{out}");
}

/// 反例：道不是整字节的掩码向量，内存布局是压紧的，不当 16 字节放，照旧报没转换
#[test]
#[should_panic(expected = "llvm.alloca")]
fn mask_slot_is_refused() {
    asm("() -> !llvm.ptr", &slot("vector<16xi1>"));
}
