//! 行为表整条流水线共用：外部方言的 op 往一份 [`Behaviors`] 上登记一次，借用它的各个 pass 都看得到；没登记时都看不到。

use functable::MultiThreadExecutor;
use mlircontext::StaticSingleAssignment;
use mlirpass::{Behaviors, Canonicalize, PassCx, PassManager, Sccp};

use crate::test_dialect::{Absorb, Constant};
use crate::{context, dialects, exec};

/// `test.absorb` 的右操作数是常量 5：认得它的折叠，结果就是常量 5
const SRC: &str = "func.func @f(%x: i32) -> i32 {
  %c5 = arith.constant 5 : i32
  %r = test.absorb %x, %c5 : i32
  return %r : i32
}
";

/// 同一张行为表（用 `setup` 登记一次）分别借给规范化与 SCCP，各自从 [`SRC`] 做起，返回两个输出
fn canonicalize_and_sccp(setup: impl FnOnce(&mut Behaviors)) -> [String; 2] {
    let ds = dialects();
    let ctx = context(&ds);
    let exec = exec();
    let mut behaviors = Behaviors::upstream(&ds);
    setup(&mut behaviors);
    let passes: [Box<dyn Fn(PassManager<MultiThreadExecutor>) -> PassManager<MultiThreadExecutor>>; 2] = [Box::new(|pm| pm.add(Canonicalize::new())), Box::new(|pm| pm.add(Sccp::new()))];
    passes.map(|add| {
        let mut cfg = ds.parse((&exec, &ctx), SRC).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        add(PassManager::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
        ds.print((&exec, &ctx), &ssa, false)
    })
}

/// 返回的是 `test.constant 5` 的结果
fn returns_folded_constant(out: &str) -> bool {
    out.lines().find_map(|l| l.trim().strip_suffix(" = test.constant 5 : i32")).is_some_and(|c| out.contains(&format!("return {c} : i32")))
}

#[test]
fn registered_once_seen_by_both_passes() {
    for out in canonicalize_and_sccp(|b| {
        b.op::<Absorb>().fold();
        b.op::<Constant>().fold();
        b.materialize_with::<Constant>("test");
    }) {
        assert!(returns_folded_constant(&out), "{out}");
    }
}

#[test]
fn unregistered_seen_by_neither_pass() {
    for out in canonicalize_and_sccp(|_| {}) {
        assert!(out.contains("test.absorb") && !returns_folded_constant(&out), "{out}");
    }
}
