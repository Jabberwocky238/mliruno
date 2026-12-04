//! Registries: specs by op, Contains, one pass on every registry that has its ops

mod toy;

use mlircontext::{Contains, OperationState, Registry, Type, SSA};
use toy::*;

#[test]
fn a_registry_is_two_words() {
    // its tag and a box
    assert!(core::mem::size_of::<Mine<'_>>() <= 2 * core::mem::size_of::<usize>());
}

#[test]
fn specs_are_every_op_in_order() {
    let names: Vec<_> = Mine::specs().iter().map(|s| s.name).collect();
    assert_eq!(names, ["toy.const", "toy.add", "toy.call", "toy.func", "toy.br", "toy.cond_br", "toy.ret", "other.noop", "other.maybe", "mine.mark"]);
    assert_eq!(Small::specs().len(), 7);
    assert_eq!(Mine::spec_of("mine.mark").map(|s| s.name), Some("mine.mark"));
    assert_eq!(Mine::spec_of("toy.add").map(|s| s.operands.len()), Some(2));
    assert!(Small::spec_of("mine.mark").is_none());
    assert_eq!(Mine::spec_of("toy.func").map(|s| s.traits.set.is_isolated_from_above), Some(true));
}

#[test]
fn contains_each_op() {
    let m: Mine<'_> = Mine::from_op(Const { value: 3 });
    assert_eq!(m.name(), "toy.const");
    assert_eq!(Contains::<Const>::as_op(&m), Some(&Const { value: 3 }));
    assert_eq!(Contains::<Add>::as_op(&m), None);
    assert_eq!(Contains::<Mark>::as_op(&m), None);
    assert!(matches!(&m, Mine::Const(_)));
    let back: Const = Contains::<Const>::into_op(m).unwrap();
    assert_eq!(back.value, 3);

    let k: Mine<'_> = Mine::from_op(Mark { tag: 7 });
    assert!(matches!(&k, Mine::Mark(_)));
    let k = Contains::<Noop>::into_op(k).unwrap_err();
    assert_eq!(Contains::<Mark>::into_op(k).unwrap().tag, 7);

    let mut n: Mine<'_> = Mine::from_op(Noop);
    assert!(Contains::<Noop>::as_op_mut(&mut n).is_some());
}

/// A pass asks for the ops it uses; it runs on any set that has them
fn fold_adds<'a, O: Registry + Contains<Add> + Contains<Const>>(ssa: &mut SSA<'a, O>) -> usize {
    let mut folded = 0;
    let ops: Vec<_> = ssa.block_ops(ssa.top()).collect();
    for op in ops {
        if !ssa.is::<Add>(op) {
            continue;
        }
        let c = |v| ssa.defining_op(v).and_then(|d| ssa.get::<Const>(d)).map(|c| c.value);
        let (Some(a), Some(b)) = (c(ssa.operand(op, 0)), c(ssa.operand(op, 1))) else { continue };
        let ty = ssa.value_type(ssa.result(op, 0)).clone();
        let k = ssa.create(Const { value: a + b }, OperationState::default().result(ty));
        ssa.insert(k, mlircontext::At::Before(op));
        let r = ssa.result(k, 0);
        ssa.replace_op(op, &[r]);
        folded += 1;
    }
    folded
}

fn adds<'a, O: Registry + Contains<Add> + Contains<Const> + Contains<Ret>>(ssa: &mut SSA<'a, O>) {
    let top = ssa.top();
    let i32 = Type::int(32);
    let a = ssa.create(Const { value: 2 }, OperationState::default().result(i32.clone()));
    let b = ssa.create(Const { value: 5 }, OperationState::default().result(i32.clone()));
    ssa.insert(a, mlircontext::At::End(top));
    ssa.insert(b, mlircontext::At::End(top));
    let (va, vb) = (ssa.result(a, 0), ssa.result(b, 0));
    let s = ssa.create(Add, OperationState::default().operand(va).operand(vb).result(i32));
    ssa.insert(s, mlircontext::At::End(top));
    let vs = ssa.result(s, 0);
    let r = ssa.create(Ret, OperationState::default().operands([vs]));
    ssa.insert(r, mlircontext::At::End(top));
}

#[test]
fn one_pass_on_every_set_that_has_its_ops() {
    let mut up: SSA<'_, Small<'_>> = SSA::new();
    adds(&mut up);
    assert_eq!(fold_adds(&mut up), 1);
    let mut mine: SSA<'_, Mine<'_>> = SSA::new();
    adds(&mut mine);
    assert_eq!(fold_adds(&mut mine), 1);
    let toy = &up;
    let consts: Vec<i64> = toy.block_ops(toy.top()).filter_map(|o| toy.get::<Const>(o).map(|c| c.value)).collect();
    assert_eq!(consts, [2, 5, 7]);
    let ret = toy.last_op(toy.top()).unwrap();
    let v = toy.operand(ret, 0);
    assert_eq!(toy.get::<Const>(toy.defining_op(v).unwrap()).unwrap().value, 7);
}

#[test]
fn groups_are_checked() {
    let mut ssa: SSA<'_, Mine<'_>> = SSA::new();
    let e = ssa.try_create_op(Mine::from_op(Add), OperationState::default().result(Type::int(1))).unwrap_err();
    assert_eq!(e.to_string(), "'toy.add' has 2 operand groups, not 0");
    let k = ssa.create(Const { value: 0 }, OperationState::default().result(Type::int(1)));
    let v = ssa.result(k, 0);
    let e = ssa.try_create_op(Mine::from_op(Maybe), OperationState::default().operands([v, v])).unwrap_err();
    assert_eq!(e.to_string(), "operand group 'x' of 'other.maybe' cannot have 2");
    let m = ssa.create(Maybe, OperationState::default().operands([]));
    assert_eq!(ssa.operand_group(m, 0), &[]);
    ssa.set_operand_group(m, 0, &[v]);
    assert_eq!(ssa.operand_group(m, 0), &[v]);
    assert_eq!(ssa.uses(v).len(), 1);
}
