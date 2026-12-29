//! 行为"提升"（Allocation / SlotAccess / PromotableRegion）：经 mem2reg 检验——槽的分配、读写、所在 region 都认得，
//! 才把槽提升成 SSA 值。每个用例一个检验点。

use std::collections::BTreeMap;

use mlircontext::{BlockId, OpId, RegionId, Ty, TypeData, ValueId};
use mlirformat::dialects::ub;
use mlircontext::{At, StaticSingleAssignment};
use mlirpass::{Access, Allocation, Mem2Reg, PromotableRegion, PromoteTable, SlotAccess};

use crate::run;
use crate::test_dialect::{Alloca, Exec, Load, Store};

/// test.alloca：槽就是结果，元素类型是结果类型；没写过时读到 poison
impl<'a> Allocation<'a> for Alloca {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        Some((ssa.op(op).result(0), ssa.cfg().interners().legacy_type(self.slot).clone()))
    }

    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, at: At, _: Ty) -> Option<ValueId> {
        let p = ub::PoisonOp { result: self.slot, ..Default::default() };
        let op = ssa.create("ub.poison", mlircontext::Op::state(&p, ssa.cfg().interners()));
        ssa.op_mut(op).insert(at);
        Some(ssa.op(op).result(0))
    }
}

impl<'a> SlotAccess<'a> for Load {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.slot == slot).then(|| Access::Load(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for Store {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.slot == slot && self.value != slot).then_some(Access::Store(self.value))
    }
}

/// test.exec：只读槽时可提升，进 region 时槽里的值就是进来前的值
impl<'a> PromotableRegion<'a> for Exec {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.region, reaching)]
    }

    fn finalize(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}

fn mem2reg(body: &str, setup: impl FnOnce(&mut PromoteTable)) -> String {
    let src = format!("func.func @f(%x: i32) -> i32 {{\n  %s = test.alloca : i32\n{body}\n  return %r : i32\n}}\n");
    let mut pass = Mem2Reg::new();
    setup(pass.promote_mut());
    run(pass, &src)
}

fn all(t: &mut PromoteTable) {
    t.add_allocation::<Alloca>().add_access::<Load>().add_access::<Store>().add_region::<Exec>();
}

const STORE_LOAD: &str = "  test.store %x, %s : i32\n  %r = test.load %s : i32";

#[test]
fn unregistered_slot_stays() {
    let out = mem2reg(STORE_LOAD, |_| {});
    assert!(out.contains("test.alloca"), "{out}");
}

#[test]
fn registered_slot_promoted() {
    let out = mem2reg(STORE_LOAD, all);
    assert!(!out.contains("test.alloca") && !out.contains("test.load"), "{out}");
    assert!(out.contains("return %arg0 : i32"), "{out}");
}

#[test]
fn unregistered_access_blocks_promotion() {
    let out = mem2reg(STORE_LOAD, |t| {
        t.add_allocation::<Alloca>().add_access::<Load>();
    });
    assert!(out.contains("test.alloca"), "{out}");
}

#[test]
fn load_before_store_reads_default_value() {
    let out = mem2reg("  %r = test.load %s : i32", all);
    assert!(out.contains("ub.poison"), "{out}");
    assert!(!out.contains("test.load"), "{out}");
}

const LOAD_IN_REGION: &str = "  test.store %x, %s : i32\n  test.exec {\n    %y = test.load %s : i32\n    test.store %y, %s : i32\n  }\n  %r = test.load %s : i32";

#[test]
fn unregistered_region_blocks_promotion() {
    let out = mem2reg(LOAD_IN_REGION, |t| {
        t.add_allocation::<Alloca>().add_access::<Load>().add_access::<Store>();
    });
    assert!(out.contains("test.alloca"), "{out}");
}

#[test]
fn region_declining_stores_blocks_promotion() {
    let out = mem2reg(LOAD_IN_REGION, all);
    assert!(out.contains("test.alloca"), "{out}");
}

#[test]
fn registered_region_promoted() {
    let out = mem2reg("  test.store %x, %s : i32\n  test.exec {\n    %y = test.load %s : i32\n  }\n  %r = test.load %s : i32", all);
    assert!(!out.contains("test.alloca") && !out.contains("test.load"), "{out}");
}
