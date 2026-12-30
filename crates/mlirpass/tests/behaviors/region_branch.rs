//! 行为"region 分支"（RegionBranch / RegionTerminator）：经 sccp 检验——认得 op 与 region 间的控制流和终结符
//! 传回的值，才能把 op 的结果算成常量。每个用例一个检验点。

use core::ops::Range;

use mlircontext::{AttrData, OpId};
use mlircontext::StaticSingleAssignment;
use mlirpass::{Behaviors, BranchCx, Point, RegionBranch, RegionTerminator, Sccp, Successor};
use smallvec::{SmallVec, smallvec};

use crate::run_with;
use crate::test_dialect::{If, Yield};

/// test.if：进入时按条件去 then（region 0）/ else（region 1），终结符回到 op 之后；结果是回传的值
impl<'a> RegionBranch<'a> for If {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> SmallVec<[Successor; 2]> {
        if let Point::Terminator(_) = from {
            return smallvec![Successor::Parent];
        }
        match cx.operand_constant(self.condition).map(|a| cx.ssa().ctx().attr_data(a)) {
            Some(AttrData::Bool(true)) => smallvec![Successor::Region(0)],
            Some(AttrData::Bool(false)) => smallvec![Successor::Region(1)],
            _ => smallvec![Successor::Region(0), Successor::Region(1)],
        }
    }

    fn inputs(&self, _: &StaticSingleAssignment<'_>, _: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..1,
        }
    }

    fn regions_at_most_once(&self) -> bool {
        true
    }
}

/// test.yield：回到 op 之后时带唯一的操作数
impl<'a> RegionTerminator<'a> for Yield {
    fn successor_operands(&self, _: Successor) -> Range<usize> {
        0..1
    }
}

/// then 回传 `t`、else 回传 `f`；`op`、`term`：登记 test.if / test.yield
fn sccp(cond: &str, t: &str, f: &str, op: bool, term: bool) -> String {
    let src = format!(
        "func.func @f(%x: i32, %b: i1) -> i32 {{
  %true = arith.constant true
  %c1 = arith.constant 1 : i32
  %c2 = arith.constant 2 : i32
  %r = test.if {cond} {{
    test.yield {t} : i32
  }} else {{
    test.yield {f} : i32
  }} : i32
  return %r : i32
}}
"
    );
    let setup = |b: &mut Behaviors| {
        if op {
            b.op::<If>().region_branch();
        }
        if term {
            b.op::<Yield>().region_terminator();
        }
    };
    run_with(Sccp::new(), setup, &src)
}

#[test]
fn unregistered_result_unknown() {
    let out = sccp("%b", "%c1", "%c1", false, false);
    assert!(!out.contains("return %c1"), "{out}");
}

#[test]
fn op_without_terminator_result_unknown() {
    let out = sccp("%b", "%c1", "%c1", true, false);
    assert!(!out.contains("return %c1"), "{out}");
}

#[test]
fn registered_yields_agree_make_constant() {
    let out = sccp("%b", "%c1", "%c1", true, true);
    assert!(out.contains("return %c1_i32 : i32"), "{out}");
}

#[test]
fn registered_yields_differ_stay_unknown() {
    let out = sccp("%b", "%c1", "%c2", true, true);
    assert!(!out.contains("return %c"), "{out}");
}

#[test]
fn registered_constant_condition_picks_region() {
    let out = sccp("%true", "%c1", "%x", true, true);
    assert!(out.contains("return %c1_i32 : i32"), "{out}");
}
