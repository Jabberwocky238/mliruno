//! 行为"改写规则"（Rule）：经 canonicalize 检验——登记的规则按根 op 生效、按收益先后试、`may_match` 能挡掉。
//! 每个用例一个检验点。

use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;
use mlirpass::{Canonicalize, RuleRewriter, Rule, RuleTable};

use crate::run;
use crate::test_dialect::{Clamp, Copy};

/// test.copy → 它的操作数
struct Forward;

impl<'a> Rule<'a> for Forward {
    type Root = Copy;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &Copy, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        rw.replace(op, &[r.input]);
        true
    }
}

/// test.copy → test.clamp（收益低于 [`Forward`]）
struct ToClamp;

impl<'a> Rule<'a> for ToClamp {
    type Root = Copy;

    fn rewrite(&self, r: &Copy, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        rw.replace_with(op, &Clamp { input: r.input, result: r.result, ..Default::default() })
    }
}

/// 不改写的规则
struct Decline;

impl<'a> Rule<'a> for Decline {
    type Root = Copy;

    fn rewrite(&self, _: &Copy, _: OpId, _: &mut RuleRewriter<'_, 'a>) -> bool {
        false
    }
}

/// `may_match` 先挡掉的规则
struct Filtered;

impl<'a> Rule<'a> for Filtered {
    type Root = Copy;

    fn rewrite(&self, r: &Copy, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        rw.replace(op, &[r.input]);
        true
    }

    fn may_match(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> bool {
        false
    }
}

fn canon(setup: impl FnOnce(&mut RuleTable)) -> String {
    let src = "func.func @f(%x: i32) -> i32 {\n  %r = test.copy %x : i32\n  return %r : i32\n}\n";
    let mut pass = Canonicalize::new();
    setup(pass.rules_mut());
    run(pass, src)
}

#[test]
fn unregistered_rule_not_applied() {
    let out = canon(|_| {});
    assert!(out.contains("test.copy"), "{out}");
}

#[test]
fn registered_rule_applied() {
    let out = canon(|t| {
        t.add(Forward);
    });
    assert!(!out.contains("test.copy"), "{out}");
    assert!(out.contains("return %arg0 : i32"), "{out}");
}

#[test]
fn registered_rule_creates_op() {
    let out = canon(|t| {
        t.add(ToClamp);
    });
    assert!(!out.contains("test.copy") && out.contains("test.clamp"), "{out}");
}

#[test]
fn higher_benefit_tried_first() {
    let out = canon(|t| {
        t.add(ToClamp).add(Forward);
    });
    assert!(!out.contains("test.clamp"), "{out}");
    assert!(out.contains("return %arg0 : i32"), "{out}");
}

#[test]
fn declining_rule_keeps_op() {
    let out = canon(|t| {
        t.add(Decline);
    });
    assert!(out.contains("test.copy"), "{out}");
}

#[test]
fn may_match_false_skips_rule() {
    let out = canon(|t| {
        t.add(Filtered);
    });
    assert!(out.contains("test.copy"), "{out}");
}
