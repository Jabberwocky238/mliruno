//! 行为"分支"（Branch）：经 sccp 检验——认得后继操作数才能把块参数算成常量，认得条件才能剪掉不走的边。
//! 每个用例一个检验点。

use mlircontext::{Attr, AttrData, Context, ValueId};
use mlirpass::{Behaviors, Branch, Sccp};

use crate::run_with;
use crate::test_dialect::CondBr;

/// test.cond_br：后继 0 为真分支、1 为假分支；条件是常量 i1 时走定一边
impl<'a> Branch<'a> for CondBr {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.true_operands } else { &self.false_operands }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.true_operands = vs;
        } else {
            self.false_operands = vs;
        }
    }

    fn condition(&self) -> Option<ValueId> {
        Some(self.condition)
    }

    fn taken_successor(&self, ctx: &Context, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        match ctx.attr_data(konst(self.condition)?) {
            AttrData::Bool(b) => Some(usize::from(!b)),
            a => Some(usize::from(a.as_i64()? == 0)),
        }
    }
}

/// 两条边各带 `t`、`f` 进同一个块，返回块参数；`register`：登记 test.cond_br 的行为
fn sccp(cond: &str, t: &str, f: &str, register: bool) -> String {
    let src = format!(
        "func.func @f(%x: i32, %b: i1) -> i32 {{
  %true = arith.constant true
  %c1 = arith.constant 1 : i32
  %c2 = arith.constant 2 : i32
  test.cond_br {cond}, ^bb1({t} : i32), ^bb1({f} : i32)
^bb1(%v: i32):
  return %v : i32
}}
"
    );
    let setup = |b: &mut Behaviors| {
        if register {
            b.op::<CondBr>().branch();
        }
    };
    run_with(Sccp::new(), setup, &src)
}

#[test]
fn unregistered_terminator_operands_unknown() {
    let out = sccp("%b", "%c1", "%c1", false);
    assert!(!out.contains("return %c1"), "{out}");
}

#[test]
fn registered_operands_agree_make_constant() {
    let out = sccp("%b", "%c1", "%c1", true);
    assert!(out.contains("return %c1_i32 : i32"), "{out}");
}

#[test]
fn registered_operands_differ_stay_unknown() {
    let out = sccp("%b", "%c1", "%c2", true);
    assert!(!out.contains("return %c"), "{out}");
}

#[test]
fn registered_constant_condition_prunes_edge() {
    let out = sccp("%true", "%c1", "%x", true);
    assert!(out.contains("return %c1_i32 : i32"), "{out}");
}

#[test]
fn unregistered_constant_condition_keeps_both_edges() {
    let out = sccp("%true", "%c1", "%x", false);
    assert!(!out.contains("return %c1"), "{out}");
}
