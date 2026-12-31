//! 记改动与不记改动的 [`Rewriter`]：同一串操作改出的 IR 相同，只有前者留下日志。

use mlircontext::{At, Attr, AttrData, Context, Mapping, OpId, StaticSingleAssignment, Ty, ValueId};
use mlirformat::dialects::{arith, cf, func};
use mlirformat::Dialects;

use crate::analysis::Shared;
use crate::behaviors::{Behaviors, WithBehaviors};
use crate::rewriter::{Change, Listen, Rewriter};

const SRC: &str = "func.func @f(%a: i32, %c: i1) -> i32 {
  %k = arith.constant 7 : i32
  %x = arith.addi %a, %k : i32
  %y = arith.muli %x, %x : i32
  %z = arith.subi %a, %y : i32
  cf.cond_br %c, ^bb1(%y : i32), ^bb2
^bb1(%p: i32):
  %q = arith.addi %p, %a : i32
  return %q : i32
^bb2:
  %u = arith.muli %a, %a : i32
  return %a : i32
}
";

/// 声明了不听的监听者：被告知任何改动就失败
struct Deaf<'s>(Shared<'s>);

impl Listen for Deaf<'_> {
    const ACTIVE: bool = false;

    fn change(&mut self, c: Change) {
        panic!("不听的监听者收到了 {c:?}");
    }

    fn replaced(&mut self, old: ValueId, new: ValueId) {
        panic!("不听的监听者收到了 {old:?} → {new:?}");
    }
}

impl<'s> WithBehaviors<'s> for Deaf<'s> {
    fn behaviors(&self) -> &'s Behaviors {
        self.0.behaviors()
    }
}

/// 各类改动都做一遍：建、克隆、挪、改操作数 / 属性 / 类型、换成别的 op、替换、删、改分支实参、拆块、并块、增删块参数
fn edits<'s, L: WithBehaviors<'s>>(rw: &mut Rewriter<'s, '_, L>) {
    let f = rw.ssa().block(rw.ssa().cfg().top()).first_op().unwrap();
    let blocks = rw.ssa().region(rw.ssa().op(f).regions()[0]).blocks().to_vec();
    let ops: Vec<OpId> = rw.ssa().block(blocks[0]).ops().collect();
    let [k, x, y, z, br] = ops[..] else { panic!("入口块有五个 op") };
    let a = rw.ssa().block(blocks[0]).args()[0];
    let result = |rw: &Rewriter<'s, '_, L>, o: OpId| rw.ssa().op(o).results()[0];
    let (kv, xv, yv) = (result(rw, k), result(rw, x), result(rw, y));

    let i32t = rw.ty_of(a);
    let s = rw.create_value(&arith::SubI { lhs: xv, rhs: kv, result: i32t, ..Default::default() }, y);
    rw.set_operand(y, 1, s);
    let c = rw.clone(x, &mut Mapping::default(), At::After(y));
    rw.move_before(c, y);
    let cv = result(rw, c);
    rw.replace_uses_if(xv, cv, |u| u.op == y);
    assert!(rw.convert(c, &arith::MulI { lhs: a, rhs: kv, result: i32t, ..Default::default() }).is_some());
    let nine: Attr = rw.ctx().attr(AttrData::int(9, Some(i32t)));
    assert!(rw.update(k, &arith::Constant { value: nine, result: i32t, ..Default::default() }));
    rw.edit_op(k, |o, ctx| o.set_attr(ctx.sym("test.mark"), nine));
    rw.erase(z);

    // 分支实参、块参数
    let p = rw.add_arg(blocks[2], i32t);
    assert!(rw.set_branch_operands(br, 1, vec![yv]));
    let last = rw.ssa().block(blocks[2]).last_op().unwrap();
    rw.replace_operand(last, a, p);
    let unused = rw.add_arg(blocks[1], i32t);
    rw.set_type(unused, Ty::INDEX);
    rw.erase_block_args(blocks[1], &[1]);

    // 拆开再并回去；整个删掉一个 op
    let u = rw.ssa().block(blocks[2]).first_op().unwrap();
    let cont = rw.split_at(u);
    let to = rw.ssa().block(cont).args()[0];
    rw.merge_blocks(cont, blocks[2], &[p]);
    assert!(!rw.ssa().op(u).results().contains(&to));
    rw.replace(u, &[p]);
    rw.replace_all_uses(xv, kv);
    rw.erase_ops(&[x]);
}

/// 在一份新读入的 IR 上跑 `f`，给出改完的文字与 `f` 的结果
fn on_fresh<R>(f: impl FnOnce(&Context, &Dialects, &Behaviors, &mut StaticSingleAssignment<'_>) -> R) -> (String, R) {
    let mut ds = Dialects::new();
    ds.add(func::FuncDialect::all());
    ds.add(arith::ArithDialect::all());
    ds.add(cf::CfDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), SRC).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = f(&ctx, &ds, &behaviors, &mut ssa);
    (ds.print((&crate::test_exec(), &ctx), &ssa, false), r)
}

/// 正例：两种改写器改出的 IR 逐字相同、都确实改了；记改动的那边新建、修改、删除都有记录
#[test]
fn same_ir_with_and_without_a_log() {
    let (before, ()) = on_fresh(|_, _, _, _| ());
    let (plain, ()) = on_fresh(|_, ds, b, ssa| Shared::over(ssa, ds, b, |rw| edits(rw)));
    let (logged, log) = on_fresh(|_, ds, b, ssa| {
        Shared::over(ssa, ds, b, |rw| {
            let mut tracked = rw.tracked();
            edits(&mut tracked);
            tracked.into_log()
        })
    });
    assert_eq!(plain, logged);
    assert_ne!(plain, before);
    assert!(log.iter().any(|c| matches!(c, Change::Inserted(_))));
    assert!(log.iter().any(|c| matches!(c, Change::Modified(_))));
    assert!(log.iter().any(|c| matches!(c, Change::Erased { ops, .. } if !ops.is_empty())));
}

/// 反例：不记改动的那边一条都没收到（[`Deaf`] 收到就失败）；pass 用的 [`Shared`] 就是这一种
#[test]
fn nothing_is_collected_without_a_log() {
    const { assert!(!Shared::ACTIVE) };
    let (deaf, ()) = on_fresh(|_, ds, b, ssa| Shared::over(ssa, ds, b, |rw| {
        let shared = *rw.listener();
        edits(&mut rw.relisten(Deaf(shared)));
    }));
    let (plain, ()) = on_fresh(|_, ds, b, ssa| Shared::over(ssa, ds, b, |rw| edits(rw)));
    assert_eq!(deaf, plain);
}

/// 循环的缓存：控制流没变就给同一份（只改 op 内容不作废），变了就重算、旧的那份内容不变；支配树同样按控制流版本更新
#[test]
fn analyses_follow_control_flow() {
    let (_, ()) = on_fresh(|_, ds, b, ssa| {
        Shared::over(ssa, ds, b, |rw| {
            let f = rw.ssa().block(rw.ssa().cfg().top()).first_op().unwrap();
            let r = rw.ssa().op(f).regions()[0];
            let blocks = rw.ssa().region(r).blocks().to_vec();
            assert!(rw.dominators(r).dominates(blocks[0], blocks[1]) && !rw.dominators(r).dominates(blocks[1], blocks[0]));
            let loops = rw.loops(r);
            assert!(loops.is_empty());
            // 只改内容：同一份
            let first = rw.ssa().block(blocks[0]).first_op().unwrap();
            rw.edit_op(first, |o, ctx| o.set_attr(ctx.sym("test.mark"), ctx.attr(mlircontext::AttrData::Unit)));
            assert!(alloc::rc::Rc::ptr_eq(&loops, &rw.loops(r)));
            // 入口跳回自己：多一个自环，别的块走不到了
            let t = rw.ssa().block(blocks[0]).last_op().unwrap();
            for i in 0..rw.ssa().op(t).successors().len() {
                rw.set_successor(t, i, blocks[0]);
            }
            let now = rw.loops(r);
            assert!(loops.is_empty() && !alloc::rc::Rc::ptr_eq(&loops, &now));
            assert!(now.len() == 1 && now[0].header == blocks[0] && now[0].contains(blocks[0]) && !now[0].contains(blocks[1]) && now[0].exits.is_empty());
            assert!(!rw.dominators(r).reachable(blocks[1]));
        })
    });
}
