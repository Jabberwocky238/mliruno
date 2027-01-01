//! 分配后的栈槽分析（aarch64-post-ra 的写转发 / 读转发 / 删死写）：地址不特定的写、栈地址逃逸时必须保守。
//!
//! 反例针对"调用、`dc zva` 声明成 `WritesAny`（地址为 None）"之后旧分析的两个错：地址不特定的写被当成"写别处"，
//! 不清空栈槽状态；栈地址交给调用 / 当数据写进内存时不算外泄。正例证明修法没有过度保守。
#![cfg(feature = "dialect-aarch64")]

use mlircontext::StaticSingleAssignment;
use mlircontext::{Context, OpId};
use mlirformat::{dialect, Dialects};
use mlirpass::{Aarch64PostRa, Behaviors, PassManager};

fn dialects() -> Dialects {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    ds
}

/// 汇编 `asm` 建成函数 `@f` 的体，跑 aarch64-post-ra，打印回汇编
fn run_asm(asm: &str) -> String {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), "module {\n  func.func private @f()\n}\n").unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let region = func_region(&ssa);
    ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
    PassManager::new().add(Aarch64PostRa::new()).run(&exec, &ds, &behaviors, &mut ssa).unwrap();
    ds.print_asm(&ctx, &ssa, region).unwrap()
}

/// IR（要写调用的隐式实参时用）跑 aarch64-post-ra，打印成汇编
fn run_ir(ir: &str) -> String {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(Aarch64PostRa::new()).run(&exec, &ds, &behaviors, &mut ssa).unwrap();
    let region = func_region(&ssa);
    ds.print_asm(&ctx, &ssa, region).unwrap()
}

fn func_region(ssa: &StaticSingleAssignment<'_>) -> mlircontext::RegionId {
    let tops: Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
    let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
    ssa.op(f).regions()[0]
}

// ---- 读转发（redundant_slot_loads）：槽里装着什么

/// 反例：中间有调用（`WritesAny`），调用之后读槽不能直接用调用之前存进去的寄存器
#[test]
fn load_after_call_not_forwarded() {
    let out = run_asm("str x19, [sp, #8]\nbl g\nldr x2, [sp, #8]\nmov x21, x2\nret\n");
    assert!(out.contains("ldr x2, [sp, #8]"), "{out}");
}

/// 反例：中间有 `dc zva`（`WritesAny`，可能清零的正是这个槽）
#[test]
fn load_after_dc_zva_not_forwarded() {
    let out = run_asm("str x19, [sp, #8]\ndc zva, x0\nldr x2, [sp, #8]\nmov x21, x2\nret\n");
    assert!(out.contains("ldr x2, [sp, #8]"), "{out}");
}

/// 正例：中间只有写另一个槽（地址已知、不重叠），读照样转发成寄存器
#[test]
fn load_after_disjoint_store_forwarded() {
    let out = run_asm("str x19, [sp, #8]\nstr x20, [sp, #16]\nldr x2, [sp, #8]\nmov x21, x2\nret\n");
    assert!(!out.contains("ldr x2, [sp, #8]"), "{out}");
}

// ---- 写转发（redundant_slot_stores）：写进去的值是不是槽里本来就有的

/// 反例：读出槽、调用、原样写回：调用可能改了槽，写回不能删（之后的 `bl h` 可能读这个槽，写回不是死写）
#[test]
fn store_back_after_call_kept() {
    let out = run_asm("ldr x19, [sp, #8]\nbl g\nstr x19, [sp, #8]\nbl h\nret\n");
    assert!(out.contains("str x19, [sp, #8]"), "{out}");
}

/// 正例：中间只写另一个槽，原样写回是多余的
#[test]
fn store_back_after_disjoint_store_removed() {
    let out = run_asm("ldr x19, [sp, #8]\nstr x20, [sp, #16]\nstr x19, [sp, #8]\nbl h\nret\n");
    assert!(!out.contains("str x19, [sp, #8]"), "{out}");
}

/// 写 x19 进槽、分叉（一边先做 `arm`）、汇合后再写一次、调用 @h（可能读槽）；之后回到 `back` 再来，或返回
fn stores_around_join(arm: &str, latch: &str) -> String {
    run_ir(&format!(
        r#"module {{
  func.func @f(%sp: !aarch64.x<31>, %a: !aarch64.x<19>, %b: !aarch64.x<20>, %c: !aarch64.x<21>) {{
    aarch64.str %a, %sp [kind = x, offset = 8] : !aarch64.x<19>, !aarch64.x<31> -> ()
    aarch64.cbz %c wide, ^join, ^arm : !aarch64.x<21>
  ^arm:
    {arm}
    aarch64.b ^join
  ^join:
    aarch64.str %a, %sp [kind = x, offset = 8] : !aarch64.x<19>, !aarch64.x<31> -> ()
    {latch}
    aarch64.cbz %c wide, ^join, ^exit : !aarch64.x<21>
  ^exit:
    %lr = aarch64.bl @h implicit(%b) : !aarch64.x<20> -> !aarch64.x<30>
    aarch64.ret %lr : !aarch64.x<30>
  }}
}}
"#
    ))
}

const SAME_SLOT: &str = "aarch64.str %b, %sp [kind = x, offset = 8] : !aarch64.x<20>, !aarch64.x<31> -> ()";
const OTHER_SLOT: &str = "aarch64.str %b, %sp [kind = x, offset = 40] : !aarch64.x<20>, !aarch64.x<31> -> ()";
const HALF_SLOT: &str = "aarch64.str %b, %sp [kind = w, offset = 12] : !aarch64.x<20>, !aarch64.x<31> -> ()";

/// 正例：各前驱（含回边）都让槽装着 x19，汇合之后原样写回是多余的
#[test]
fn store_back_after_join_of_same_values_removed() {
    let out = stores_around_join(OTHER_SLOT, OTHER_SLOT);
    assert_eq!(out.matches("str x19, [sp, #8]").count(), 1, "{out}");
}

/// 反例：一个前驱改了槽（整个或一半），汇合之后写回不能删
#[test]
fn store_back_after_join_of_different_values_kept() {
    for arm in [SAME_SLOT, HALF_SLOT] {
        let out = stores_around_join(arm, OTHER_SLOT);
        assert_eq!(out.matches("str x19, [sp, #8]").count(), 2, "{out}");
    }
}

/// 反例：槽只在循环体末尾被改：第一遍走到循环头时还不知道，回边传回来之后写回不能删
#[test]
fn store_back_in_loop_kept_when_latch_changes_slot() {
    for latch in [SAME_SLOT, HALF_SLOT] {
        // 先调用：汇合处的写有人读，不是死写
        let out = stores_around_join(OTHER_SLOT, &format!("%r = aarch64.bl @h implicit(%b) : !aarch64.x<20> -> !aarch64.x<30>\n    {latch}"));
        assert_eq!(out.matches("str x19, [sp, #8]").count(), 2, "{out}");
    }
}

// ---- 删死写（dead_slot_stores）：栈地址外泄时经别的指针的读也可能读到槽

/// 反例：槽的地址交给调用（隐式实参 x0）逃逸，之后写槽、再经 x20 读：x20 可能就是那个地址，写不能删
#[test]
fn store_kept_when_slot_address_escapes_to_call() {
    let out = run_ir(
        r#"module {
  func.func @f(%arg0: !aarch64.x<31>, %arg1: !aarch64.x<19>, %arg2: !aarch64.x<20>) {
    %0 = aarch64.add_imm %arg0, 8 : !aarch64.x<31> -> !aarch64.x<0>
    %1 = aarch64.bl @g implicit(%0) : !aarch64.x<0> -> !aarch64.x<30>
    aarch64.str %arg1, %arg0 [kind = x, offset = 8] : !aarch64.x<19>, !aarch64.x<31> -> ()
    %2 = aarch64.ldr %arg2 [offset = 0] : !aarch64.x<20> -> !aarch64.x<3>
    aarch64.ret %1 implicit(%2) : !aarch64.x<30>, !aarch64.x<3>
  }
}
"#,
    );
    assert!(out.contains("str x19, [sp, #8]"), "{out}");
}

/// 反例：槽的地址当数据写进内存（`str x0, [x22]`）逃逸，同上
#[test]
fn store_kept_when_slot_address_stored_to_memory() {
    let out = run_asm("add x0, sp, #8\nstr x0, [x22]\nstr x19, [sp, #8]\nldr x3, [x20]\nmov x21, x3\nret\n");
    assert!(out.contains("str x19, [sp, #8]"), "{out}");
}

/// 正例：槽的地址只当读的基址用（没逃逸），中间的调用也没拿到它：写之后没人读这个槽，删掉
#[test]
fn store_removed_when_slot_address_does_not_escape() {
    let out = run_asm("add x0, sp, #8\nldr x5, [x0]\nmov x23, x5\nbl g\nstr x19, [sp, #8]\nldr x3, [x20]\nmov x21, x3\nret\n");
    assert!(!out.contains("str x19, [sp, #8]"), "{out}");
}

/// 正例：多余的读（第二条）的结果又存进另一个槽，从那个槽再读也多余：两条都换成第一条读出的值
#[test]
fn chained_redundant_loads() {
    let out = run_asm("ldr x3, [sp, #8]\nadd x4, x3, #1\nldr x3, [sp, #8]\nstr x3, [sp, #16]\nldr x3, [sp, #16]\nadd x0, x3, x4\nret\n");
    assert_eq!(out.matches("ldr x").count(), 1, "{out}");
}

/// 反例：同样的形状，再读之前那个寄存器被改写了，最后一条读要留
#[test]
fn chained_load_kept_after_clobber() {
    let out = run_asm("ldr x3, [sp, #8]\nadd x4, x3, #1\nldr x3, [sp, #8]\nstr x3, [sp, #16]\nbl g\nldr x3, [sp, #16]\nadd x0, x3, #1\nret\n");
    assert!(out.contains("ldr x3, [sp, #16]"), "{out}");
}

/// 正例：拷贝的源是另一条拷贝的结果（中间隔着调用，复制传播合不掉），两条都换成 `mov`
#[test]
fn chained_copies_become_mov() {
    let out = run_asm("add x19, x0, #0\nbl g\nadd x20, x19, #0\nbl g\nadd x0, x20, #0\nadd x1, x19, #0\nbl g\nret\n");
    assert!(out.contains("mov x19, x0") && !out.contains("#0"), "{out}");
}
