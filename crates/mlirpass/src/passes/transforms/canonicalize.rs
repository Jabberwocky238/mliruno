//! `Canonicalize`：贪心地反复折叠、删死代码，直到不再变化（对应 MLIR 的 `-canonicalize`，行为与其驱动一致）。
//!
//! 每一轮（最多 10 轮，没有改动就停）：
//! 1. 先序预扫描：已有的常量（`ConstantLike` 且折叠表能取到值）按（所在入口块、值、类型）去重；留下的挪到最近的
//!    隔离 op（`IsIsolatedFromAbove`，或 pass 所在的 op）入口块开头（前一个已是本轮登记的常量则不挪）。
//!    所有留下的 op 依先序进入工作表。
//! 2. 工作表是去重的栈：死的 op 删掉（查 pass 保存的 [`EffectsTable`]）；非常量的 op 折叠（查 pass 保存的
//!    [`FoldTable`]）。折出来的常量物化在被折叠的 op 原位置，下一轮的预扫描再把它挪上去。
//! 3. 改动后入表：新建的 op；被替换的值的使用者；删掉的 op 的操作数中剩余使用不超过两个的，其定义 op。

use std::collections::HashMap;

use mlircontext::{Attribute, BlockId, Context, OpId, Traits, Type};
use mlirformat::{At, Dialects, SsaCfg};

use crate::{EffectsTable, Exec, FoldOutcome, FoldTable, Folded, Pass, PassCx, PassError};

/// 最多跑几轮
const MAX_ITERATIONS: usize = 10;

/// 规范化
pub struct Canonicalize {
    effects: EffectsTable,
    fold: FoldTable,
}

impl Default for Canonicalize {
    fn default() -> Self {
        Self {
            effects: EffectsTable::upstream(),
            fold: FoldTable::upstream(),
        }
    }
}

impl Canonicalize {
    /// 登记了上游方言副作用与折叠的规范化
    pub fn new() -> Self {
        Self::default()
    }

    /// 副作用表：外部扩展在这里登记自己的 op
    pub fn effects_mut(&mut self) -> &mut EffectsTable {
        &mut self.effects
    }

    /// 折叠表：外部扩展在这里登记自己的 op 与常量
    pub fn fold_mut(&mut self) -> &mut FoldTable {
        &mut self.fold
    }
}

impl Pass for Canonicalize {
    fn name(&self) -> &str {
        "canonicalize"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let mut d = Driver {
            pass: self,
            ctx: cx.ctx(),
            dialects: cx.dialects(),
            root: op,
            work: Worklist::default(),
            known: Vec::new(),
        };
        for _ in 0..MAX_ITERATIONS {
            if !d.iteration(ssa) {
                break;
            }
        }
        Ok(())
    }
}

/// 去重的栈；删掉的 op 留空位
#[derive(Default)]
struct Worklist {
    list: Vec<Option<OpId>>,
    at: HashMap<OpId, usize>,
}

impl Worklist {
    fn push(&mut self, o: OpId) {
        if let std::collections::hash_map::Entry::Vacant(e) = self.at.entry(o) {
            e.insert(self.list.len());
            self.list.push(Some(o));
        }
    }

    fn pop(&mut self) -> Option<OpId> {
        while let Some(x) = self.list.pop() {
            if let Some(o) = x {
                self.at.remove(&o);
                return Some(o);
            }
        }
        None
    }

    fn remove(&mut self, o: OpId) {
        if let Some(i) = self.at.remove(&o) {
            self.list[i] = None;
        }
    }

    /// 倒过来，让栈按原来的顺序弹出
    fn reverse(&mut self) {
        self.list.reverse();
        let n = self.list.len();
        for i in self.at.values_mut() {
            *i = n - 1 - *i;
        }
    }

    fn clear(&mut self) {
        self.list.clear();
        self.at.clear();
    }
}

/// 本轮登记的常量：所在入口块、值、类型、常量 op
type Known<'a> = Vec<(BlockId, Attribute<'static>, Type<'a>, OpId)>;

struct Driver<'p, 'a> {
    pass: &'p Canonicalize,
    ctx: &'p Context,
    dialects: &'p Dialects,
    root: OpId,
    work: Worklist,
    known: Known<'a>,
}

impl<'a> Driver<'_, 'a> {
    /// 一轮；有改动返回 `true`
    fn iteration(&mut self, ssa: &mut SsaCfg<'a>) -> bool {
        self.work.clear();
        self.known.clear();
        let ops: Vec<OpId> = ssa.preorder(self.root).skip(1).collect();
        for o in ops {
            if ssa.contains(o) && self.insert_known(ssa, o) {
                self.work.push(o);
            }
        }
        self.work.reverse();
        let mut changed = false;
        while let Some(o) = self.work.pop() {
            if !ssa.contains(o) {
                continue;
            }
            if self.pass.effects.trivially_dead(self.ctx, ssa, o) {
                self.erase(ssa, o);
                changed = true;
                continue;
            }
            if self.ctx.has_trait(ssa.op(o), Traits::CONSTANT_LIKE) {
                continue;
            }
            match self.pass.fold.fold(self.ctx, ssa, o) {
                FoldOutcome::None => {}
                FoldOutcome::InPlace => {
                    self.work.push(o);
                    changed = true;
                }
                FoldOutcome::Replace(rs) => changed |= self.replace(ssa, o, rs),
            }
        }
        changed
    }

    /// 预扫描时登记常量 `o`：与已登记的同值常量重复就并过去、删掉，返回 `false`；否则必要时挪到入口块开头
    fn insert_known(&mut self, ssa: &mut SsaCfg<'a>, o: OpId) -> bool {
        if !self.ctx.has_trait(ssa.op(o), Traits::CONSTANT_LIKE) {
            return true;
        }
        let (Some(a), Some(block)) = (self.pass.fold.constant_value(self.ctx, ssa, o), self.insertion_block(ssa, o)) else {
            return true;
        };
        let ty = ssa.value_type(ssa.result(o, 0)).clone();
        if let Some(c) = self.known.iter().find(|c| c.0 == block && c.1 == a && c.2 == ty) {
            let keep = c.3;
            self.replace_uses(ssa, o, &[ssa.result(keep, 0)]);
            self.erase(ssa, o);
            return false;
        }
        let owned = |x: OpId| self.known.iter().any(|c| c.3 == x);
        if ssa.parent_block(o) != Some(block) || (ssa.first_op(block) != Some(o) && !ssa.prev_op(o).is_some_and(owned)) {
            ssa.move_op(o, At::Start(block));
        }
        self.known.push((block, a, ty, o));
        true
    }

    /// 删掉 `o`：它的操作数中剩余使用不超过两个（含 `o` 自己外最多一个）的，定义 op 入表
    fn erase(&mut self, ssa: &mut SsaCfg<'a>, o: OpId) {
        let inner: Vec<OpId> = ssa.preorder(o).collect();
        for &x in &inner {
            for &v in ssa.operands(x) {
                let Some(d) = ssa.defining_op(v) else { continue };
                if inner.contains(&d) {
                    continue;
                }
                let mut others = ssa.uses(v).iter().map(|u| u.op).filter(|&u| u != x);
                let first = others.next();
                if others.any(|u| Some(u) != first) {
                    continue;
                }
                self.work.push(d);
            }
        }
        for &x in &inner {
            self.work.remove(x);
        }
        ssa.erase(o);
    }

    /// `o` 的各结果改用 `with`，使用者入表
    fn replace_uses(&mut self, ssa: &mut SsaCfg<'a>, o: OpId, with: &[mlircontext::ValueId]) {
        for (old, &new) in ssa.results(o).to_vec().into_iter().zip(with) {
            let users: Vec<OpId> = ssa.uses(old).iter().map(|u| u.op).collect();
            ssa.replace_all_uses(old, new);
            for u in users {
                self.work.push(u);
            }
        }
    }

    /// 用 `rs` 替换 `o` 的各个结果（常量物化在 `o` 之前），再删掉 `o`；物化不了时撤销、保留 `o`
    fn replace(&mut self, ssa: &mut SsaCfg<'a>, o: OpId, rs: Vec<Folded>) -> bool {
        let dialect = ssa.name(o).split('.').next().unwrap_or("").to_owned();
        let mut with = Vec::with_capacity(rs.len());
        let mut made = Vec::new();
        for (i, r) in rs.into_iter().enumerate() {
            match r {
                Folded::Value(v) => with.push(v),
                Folded::Attr(a) => {
                    let ty = ssa.value_type(ssa.result(o, i)).clone();
                    let Some((name, mut st)) = self.pass.fold.materialize(&dialect, &a, &ty) else {
                        for m in made {
                            ssa.erase(m);
                        }
                        return false;
                    };
                    // 登记的 op 编号：之后才能按 trait 位认出它是常量
                    st.kind = self.dialects.kind_of(&name);
                    let c = ssa.create(name, st);
                    ssa.insert(c, At::Before(o));
                    made.push(c);
                    // 物化出的必须是认得出的常量，否则它会被再次折叠、再次物化，永不停止
                    if !self.ctx.has_trait(ssa.op(c), Traits::CONSTANT_LIKE) {
                        for m in made {
                            ssa.erase(m);
                        }
                        return false;
                    }
                    with.push(ssa.result(c, 0));
                }
            }
        }
        for &m in &made {
            self.work.push(m);
        }
        self.replace_uses(ssa, o, &with);
        self.erase(ssa, o);
        true
    }

    /// `o` 外面最近的隔离 op（或 pass 所在的 op）第一个 region 的入口块
    fn insertion_block(&self, ssa: &SsaCfg<'_>, o: OpId) -> Option<BlockId> {
        let scope = ssa.ancestors(o).find(|&p| p == self.root || self.ctx.has_trait(ssa.op(p), Traits::IS_ISOLATED_FROM_ABOVE))?;
        let r = *ssa.regions(scope).first()?;
        ssa.blocks(r).first().copied()
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func};
    use mlirformat::{Dialect, Dialects, parse, print};
    use moremath::ThreadSingle;

    use super::*;
    use crate::PassManager;

    fn setup() -> (Context, Dialects) {
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::Constant>();
        a.register_op::<arith::AddI>();
        a.register_op::<arith::SubI>();
        a.register_op::<arith::MulI>();
        a.register_op::<arith::AndI>();
        let mut d = Dialects::new();
        d.add(f);
        d.add(a);
        let mut ctx = Context::new();
        d.declare_traits(&mut ctx);
        (ctx, d)
    }

    fn run(src: &str) -> String {
        let (ctx, ds) = setup();
        let mut ssa = parse(&ds, &ctx, src).unwrap();
        PassManager::on("func.func").add(Canonicalize::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
        print(&ds, &ctx, &ssa, false)
    }

    /// 期望输出都取自 mlir-opt --canonicalize（LLVM 23.1.5）
    fn check(src: &str, want: &str) {
        assert_eq!(run(src), want);
    }

    /// 常量算出来；x + 0、x * 1 化简；x - x 为 0；死掉的常量删掉；已有的 0 被复用
    #[test]
    fn folds_arith() {
        check(
            "func.func @f(%arg0: i32) -> (i32, i32, i32) {
  %c2_i32 = arith.constant 2 : i32
  %c3_i32 = arith.constant 3 : i32
  %c0_i32 = arith.constant 0 : i32
  %c1_i32 = arith.constant 1 : i32
  %0 = arith.muli %c2_i32, %c3_i32 : i32
  %1 = arith.addi %arg0, %c0_i32 : i32
  %2 = arith.muli %1, %c1_i32 : i32
  %3 = arith.subi %2, %2 : i32
  return %0, %2, %3 : i32, i32, i32
}
",
            "func.func @f(%arg0: i32) -> (i32, i32, i32) {
  %c6_i32 = arith.constant 6 : i32
  %c0_i32 = arith.constant 0 : i32
  return %c6_i32, %arg0, %c0_i32 : i32, i32, i32
}
",
        );
    }

    /// 交换律：常量挪到右边再化简；溢出按位宽回绕；重复的常量合并；幂等 andi x, x → x
    #[test]
    fn commutative_wrap_dedup() {
        check(
            "func.func @g(%arg0: i8, %arg1: i32) -> (i8, i8, i32, i32, i32) {
  %c0_i8 = arith.constant 0 : i8
  %c127_i8 = arith.constant 127 : i8
  %0 = arith.addi %c0_i8, %arg0 : i8
  %1 = arith.addi %c127_i8, %c127_i8 : i8
  %c5_i32 = arith.constant 5 : i32
  %2 = arith.andi %arg1, %c5_i32 : i32
  %c5_i32_0 = arith.constant 5 : i32
  %3 = arith.andi %c5_i32_0, %arg1 : i32
  %4 = arith.andi %arg1, %arg1 : i32
  return %0, %1, %2, %3, %4 : i8, i8, i32, i32, i32
}
",
            "func.func @g(%arg0: i8, %arg1: i32) -> (i8, i8, i32, i32, i32) {
  %c5_i32 = arith.constant 5 : i32
  %c-2_i8 = arith.constant -2 : i8
  %0 = arith.andi %arg1, %c5_i32 : i32
  %1 = arith.andi %arg1, %c5_i32 : i32
  return %arg0, %c-2_i8, %0, %1, %arg1 : i8, i8, i32, i32, i32
}
",
        );
    }

    /// 常量的位置：已有常量先挪到开头，折出来的新常量下一轮才挪上去，所以顺序取决于原来的先后
    #[test]
    fn constant_order() {
        check(
            "func.func @a(%arg0: i32) -> (i8, i32) {
  %c127_i8 = arith.constant 127 : i8
  %0 = arith.addi %c127_i8, %c127_i8 : i8
  %c5_i32 = arith.constant 5 : i32
  %1 = arith.andi %arg0, %c5_i32 : i32
  return %0, %1 : i8, i32
}
func.func @b(%arg0: i32) -> (i8, i32) {
  %c5_i32 = arith.constant 5 : i32
  %0 = arith.andi %arg0, %c5_i32 : i32
  %c127_i8 = arith.constant 127 : i8
  %1 = arith.addi %c127_i8, %c127_i8 : i8
  return %1, %0 : i8, i32
}
func.func @c() -> (i8, i8) {
  %c1_i8 = arith.constant 1 : i8
  %c2_i8 = arith.constant 2 : i8
  %0 = arith.addi %c1_i8, %c1_i8 : i8
  %1 = arith.addi %c2_i8, %c2_i8 : i8
  return %0, %1 : i8, i8
}
",
            "func.func @a(%arg0: i32) -> (i8, i32) {
  %c5_i32 = arith.constant 5 : i32
  %c-2_i8 = arith.constant -2 : i8
  %0 = arith.andi %arg0, %c5_i32 : i32
  return %c-2_i8, %0 : i8, i32
}
func.func @b(%arg0: i32) -> (i8, i32) {
  %c-2_i8 = arith.constant -2 : i8
  %c5_i32 = arith.constant 5 : i32
  %0 = arith.andi %arg0, %c5_i32 : i32
  return %c-2_i8, %0 : i8, i32
}
func.func @c() -> (i8, i8) {
  %c2_i8 = arith.constant 2 : i8
  %c4_i8 = arith.constant 4 : i8
  return %c2_i8, %c4_i8 : i8, i8
}
",
        );
    }
}
