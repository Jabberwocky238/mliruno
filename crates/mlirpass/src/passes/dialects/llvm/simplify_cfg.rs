//! `instcombine` 里 llvm 方言分支的化简（LLVM SimplifyCFG 的常用部分；做法同 cf 方言的规范化规则，见
//! `behaviors/rewrite/cf.rs`，上游的 llvm 方言没有这些规则）：
//! - `llvm.br`：后继只有这一条入边时并进来；越过只有一个 `llvm.br` 的后继（空转块）；各前驱传来同一个值的块参数换成那个值。
//! - `llvm.cond_br`：条件为常量、两个后继相同（操作数不同时用 `llvm.select` 选）→ `llvm.br`；越过空转后继；
//!   一个后继只有 `llvm.unreachable` → 跳到另一个。
//! - `llvm.switch`：只有默认分支、值为常量 → `llvm.br`；越过空转后继；去掉与默认分支去向、操作数都相同的分支；
//!   默认分支只有 `llvm.unreachable` 时，各分支只是把分支值当参数传给同一块 → 直接跳过去，否则最后一个分支当默认分支。
//!
//! 不可达块与死块参数由规范化驱动每轮的区域化简删掉。

use alloc::vec::Vec;
use std::collections::HashSet;

use mlircontext::{Attribute, BlockId, IntoStatic, OpId, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{Def, SsaCfg};

use super::super::super::conversions::case_values;
use crate::behaviors::uniform_block_args;
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(Br);
    t.add(CondBr);
    t.add(Switch);
}

/// 块 `b` 末尾的 `llvm.br`
fn br_of(ssa: &SsaCfg<'_>, b: BlockId) -> Option<(OpId, llvm::BrOp)> {
    let t = ssa.block(b).last_op()?;
    Some((t, ssa.op(t).get::<llvm::BrOp>()?))
}

/// 后继 `succ` 只有一个无条件跳转时越过它：新的后继与传给它的操作数（MLIR 的 `collapseBranch`）
fn collapse(ssa: &SsaCfg<'_>, succ: BlockId, operands: &[ValueId]) -> Option<(BlockId, Vec<ValueId>)> {
    if ssa.block(succ).len() != 1 {
        return None;
    }
    let (t, br) = br_of(ssa, succ)?;
    if ssa.block(succ).args().iter().any(|&a| ssa.value(a).uses().iter().any(|u| u.op != t)) {
        return None;
    }
    let dest = br.dest;
    if dest == succ {
        return None;
    }
    // 不越过只由跳转组成的环
    let mut visited = HashSet::from([succ, dest]);
    let mut next = br_of(ssa, dest).filter(|_| ssa.block(dest).len() == 1);
    while let Some((_, n)) = next {
        if !visited.insert(n.dest) {
            return None;
        }
        next = br_of(ssa, n.dest).filter(|_| ssa.block(n.dest).len() == 1);
    }
    let ops = br
        .dest_operands
        .iter()
        .map(|&v| match ssa.value(v).def() {
            Def::Arg(b, i) if b == succ => operands[i as usize],
            _ => v,
        })
        .collect();
    Some((dest, ops))
}

/// 在 `root` 之前新建 `llvm.br`，再删掉 `root`
fn replace_with_br(rw: &mut Rewriter<'_, '_>, root: OpId, dest: BlockId, dest_operands: Vec<ValueId>) -> bool {
    rw.create(&llvm::BrOp { dest, dest_operands, ..Default::default() }, root);
    rw.replace(root, &[]);
    true
}

/// 各分支 `cs` 跳同一块，每个参数位置上要么各分支传同一个值、要么各分支传等于自己分支值的常量（类型同 `value`）：
/// 合成的参数（后一种位置换成 `value`）
fn forwarded(ssa: &SsaCfg<'_>, value: ValueId, cs: &[Case]) -> Option<Vec<ValueId>> {
    let first = cs.first()?;
    if cs.iter().any(|c| c.dest != first.dest || c.operands.len() != first.operands.len()) {
        return None;
    }
    let ty = ssa.value(value).ty();
    let w = ty.int_width().map_or(64, |(w, _)| w);
    let m = |x: i64| if w >= 64 { x as u64 } else { (x as u64) & ((1u64 << w) - 1) };
    (0..first.operands.len())
        .map(|i| {
            if cs.iter().all(|c| c.operands[i] == first.operands[i]) {
                return Some(first.operands[i]);
            }
            let is_value = cs.iter().all(|c| {
                let v = c.operands[i];
                ssa.value(v).ty() == ty && const_int(ssa, v).is_some_and(|k| m(k) == m(c.value))
            });
            is_value.then_some(value)
        })
        .collect()
}

/// 块里只有 `llvm.unreachable`
fn is_unreachable(ssa: &SsaCfg<'_>, b: BlockId) -> bool {
    ssa.block(b).len() == 1 && ssa.block(b).last_op().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>())
}

/// 各后继里统一的块参数换成传入的值
fn uniform_successors(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let mut changed = false;
    for s in rw.ssa().op(op).successors().to_vec() {
        changed |= uniform_block_args(rw, s);
    }
    changed
}

/// 整数常量（`llvm.mlir.constant`）的值
fn const_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    match &c.value {
        Attribute::Bool(b) => Some(i64::from(*b)),
        Attribute::Int { lit, .. } => match lit.trim() {
            "true" => Some(1),
            "false" => Some(0),
            s => super::super::super::conversions::parse_int(s),
        },
        _ => None,
    }
}

// ---- llvm.br ----

struct Br;

impl<'a> Rule<'a> for Br {
    type Root = llvm::BrOp;

    fn rewrite(&self, r: &llvm::BrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(parent) = ssa.op(op).parent_block() else { return false };
        let succ = r.dest;
        if succ == parent {
            return false;
        }
        // 后继只有这一条入边：并进来
        if ssa.block(succ).preds().len() == 1 && !r.dest_operands.iter().any(|&v| matches!(ssa.value(v).def(), Def::Arg(b, _) if b == succ)) {
            rw.erase(op);
            rw.merge_blocks(succ, parent, &r.dest_operands);
            return true;
        }
        if let Some((dest, ops)) = collapse(ssa, succ, &r.dest_operands) {
            return replace_with_br(rw, op, dest, ops);
        }
        uniform_block_args(rw, succ)
    }
}

// ---- llvm.cond_br ----

struct CondBr;

impl<'a> Rule<'a> for CondBr {
    type Root = llvm::CondBrOp;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        // 条件是常量
        if let Some(c) = const_int(ssa, r.condition) {
            return if c & 1 == 1 {
                replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone())
            } else {
                replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone())
            };
        }
        // 两个后继相同
        if r.true_dest == r.false_dest {
            if r.true_dest_operands == r.false_dest_operands {
                return replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone());
            }
            let parent = ssa.op(op).parent_block();
            let only_from_here = ssa.block(r.true_dest).preds().iter().all(|u| ssa.op(u.op).parent_block() == parent);
            if only_from_here {
                let mut merged = Vec::with_capacity(r.true_dest_operands.len());
                for (&t, &f) in r.true_dest_operands.iter().zip(&r.false_dest_operands) {
                    if t == f {
                        merged.push(t);
                        continue;
                    }
                    let res = rw.ssa().value(t).ty().clone().into_static();
                    merged.push(rw.create_value(&llvm::SelectOp { condition: r.condition, true_value: t, false_value: f, res, ..Default::default() }, op));
                }
                return replace_with_br(rw, op, r.true_dest, merged);
            }
        }
        // 一个后继不可达
        if is_unreachable(ssa, r.true_dest) && !is_unreachable(ssa, r.false_dest) {
            return replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone());
        }
        if is_unreachable(ssa, r.false_dest) && !is_unreachable(ssa, r.true_dest) {
            return replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone());
        }
        // 越过空转后继
        let t = collapse(ssa, r.true_dest, &r.true_dest_operands);
        let f = collapse(ssa, r.false_dest, &r.false_dest_operands);
        if t.is_some() || f.is_some() {
            let (true_dest, true_dest_operands) = t.unwrap_or((r.true_dest, r.true_dest_operands.clone()));
            let (false_dest, false_dest_operands) = f.unwrap_or((r.false_dest, r.false_dest_operands.clone()));
            let n = llvm::CondBrOp { condition: r.condition, branch_weights: r.branch_weights.clone(), true_dest, true_dest_operands, false_dest, false_dest_operands, ..Default::default() };
            rw.create(&n, op);
            rw.replace(op, &[]);
            return true;
        }
        uniform_successors(rw, op)
    }
}

// ---- llvm.switch ----

/// 一个分支：值、后继、操作数
struct Case {
    value: i64,
    dest: BlockId,
    operands: Vec<ValueId>,
}

fn cases(s: &llvm::SwitchOp) -> Option<Vec<Case>> {
    let values = case_values(&s.case_values)?;
    let sizes = s.case_operand_segments.dense_values().unwrap_or_default();
    if values.len() != s.case_destinations.len() {
        return None;
    }
    let mut at = 0;
    let mut out = Vec::with_capacity(values.len());
    for (i, (&dest, value)) in s.case_destinations.iter().zip(values).enumerate() {
        let n = sizes.get(i).copied().unwrap_or(0) as usize;
        out.push(Case { value, dest, operands: s.case_operands.get(at..at + n)?.to_vec() });
        at += n;
    }
    Some(out)
}

/// 按分支新建 `llvm.switch`（只保留 `keep` 里的分支，各分支可换去向）
fn rebuild(rw: &mut Rewriter<'_, '_>, root: OpId, s: &llvm::SwitchOp, default: (BlockId, Vec<ValueId>), cs: Vec<Case>) -> bool {
    if cs.is_empty() {
        return replace_with_br(rw, root, default.0, default.1);
    }
    let ty = rw.ssa().value(s.value).ty().clone().into_static();
    let vs: Vec<alloc::string::String> = cs.iter().map(|c| alloc::format!("{}", c.value)).collect();
    let case_values = Some(Attribute::Builtin {
        name: "dense".into(),
        body: alloc::format!("<[{}]>", vs.join(", ")).into(),
        ty: Some(mlirformat::Cursor::fixed_type(&alloc::format!("vector<{}x{}>", vs.len(), ty))),
    });
    let sizes: Vec<usize> = cs.iter().map(|c| c.operands.len()).collect();
    let mut n = llvm::SwitchOp {
        value: s.value,
        default_destination: default.0,
        default_operands: default.1,
        case_values,
        case_operand_segments: mlircontext::NamedAttr::of("case_operand_segments", Attribute::dense_i32(&sizes)).value.expect("a dense array"),
        ..Default::default()
    };
    for c in cs {
        n.case_destinations.push(c.dest);
        n.case_operands.extend(c.operands);
    }
    rw.create(&n, root);
    rw.replace(root, &[]);
    true
}

struct Switch;

impl<'a> Rule<'a> for Switch {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(all) = cases(r) else { return false };
        // 值是常量：跳到对应分支
        if let Some(k) = const_int(ssa, r.value) {
            let w = ssa.value(r.value).ty().int_width().map_or(64, |(w, _)| w);
            let m = |x: i64| if w >= 64 { x as u64 } else { (x as u64) & ((1u64 << w) - 1) };
            return match all.into_iter().find(|c| m(c.value) == m(k)) {
                Some(c) => replace_with_br(rw, op, c.dest, c.operands),
                None => replace_with_br(rw, op, r.default_destination, r.default_operands.clone()),
            };
        }
        let n = all.len();
        // 去掉与默认分支相同的分支；越过空转后继
        let mut changed = false;
        let mut kept = Vec::with_capacity(n);
        for mut c in all {
            if c.dest == r.default_destination && c.operands == r.default_operands {
                changed = true;
                continue;
            }
            if let Some((d, ops)) = collapse(ssa, c.dest, &c.operands) {
                (c.dest, c.operands) = (d, ops);
                changed = true;
            }
            kept.push(c);
        }
        let mut default = match collapse(ssa, r.default_destination, &r.default_operands) {
            Some(x) => {
                changed = true;
                x
            }
            None => (r.default_destination, r.default_operands.clone()),
        };
        // 默认分支走不到（只有 `llvm.unreachable`）：各分支跳同一块、参数要么相同要么就是分支值时直接跳过去，
        // 否则最后一个分支当默认分支
        if is_unreachable(ssa, default.0) && !kept.is_empty() {
            if let Some(ops) = forwarded(ssa, r.value, &kept) {
                return replace_with_br(rw, op, kept[0].dest, ops);
            }
            if let Some(last) = kept.pop() {
                default = (last.dest, last.operands);
                changed = true;
            }
        }
        if changed || kept.is_empty() {
            return rebuild(rw, op, r, default, kept);
        }
        uniform_successors(rw, op)
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use crate::{InstCombine, PassCx, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 默认分支走不到：只是把分支值传下去的 switch 直接跳；别的 switch 最后一个分支当默认分支
    #[test]
    fn switch_unreachable_default() {
        let src = r#"llvm.func @f(%x: i64, %y: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.switch %x : i64, ^bb1 [
    0: ^bb2(%c0, %y : i64, i64),
    1: ^bb2(%c1, %y : i64, i64)
  ]
^bb1:
  llvm.unreachable
^bb2(%a: i64, %b: i64):
  llvm.switch %a : i64, ^bb1 [
    0: ^bb3,
    1: ^bb4
  ]
^bb3:
  llvm.return %b : i64
^bb4:
  llvm.return %a : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: i64, %arg1: i64) -> i64 {
  llvm.switch %arg0 : i64, ^bb2 [
    0: ^bb1
  ]
^bb1:  // pred: ^bb0
  llvm.return %arg1 : i64
^bb2:  // pred: ^bb0
  llvm.return %arg0 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }
}
