//! `Reassociate`（`llvm-reassociate`，仿 LLVM `Reassociate`）：可结合可交换的整数运算链按操作数的秩重排。
//!
//! - 链：同一种 `add` / `mul` / `and` / `or` / `xor`、同一类型的 op，中间结果只有一处用、且用它的是同种 op 时展开成树；
//!   树根是结果不再被同种 op 唯一使用的那个。叶子至少 3 个才重排。
//! - 秩：常量 0；函数参数 1；其余按定义的位置（块按支配树先序、块里按次序，块参数在块首）递增——越早算出来秩越低。
//! - 重排：常量叶子合成一个；其余叶子按秩从低到高左结合 `((l0 ∘ l1) ∘ l2) ∘ …`，常量最后接上；秩最高（最晚算出来的）
//!   叶子最后合进来，依赖链上只剩一次运算（sha1 每轮 `e + rotl(a, 5) + f + (w + k)`：原来 `rotl(a)` 第一个加，a 的依赖链每轮
//!   ror + 3 次 add；重排后 `e + f + (w + k)` 先算，`rotl(a)` 最后加，链上 ror + 1 次 add）。循环不变的叶子秩低，先合在一起，
//!   之后 LICM 能整个提出循环。
//! - 新 op 放在树根的位置（叶子都支配它）；溢出标志（nsw / nuw）、`or disjoint` 重排后不一定成立，一律去掉。
//! - 叶子顺序本来就是这样、也没有常量可合时不动。

use alloc::vec::Vec;

use mlircontext::{IdMap, OpId, RegionId, Traits, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, Def, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, mask, width};
use super::loops::Cfg;
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 相邻两个块（支配树先序）的基础秩相差多少
const RANK_STEP: u32 = 1 << 16;

/// 一棵树至多展开这么多个叶子
const MAX_LEAVES: usize = 64;

/// 可结合可交换的整数运算链按秩重排
#[derive(Default)]
pub struct Reassociate;

impl Reassociate {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for Reassociate {
    fn name(&self) -> &str {
        "llvm-reassociate"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            reassociate_region(cx, ssa, r);
        }
        Ok(())
    }
}

/// 运算种类
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Add,
    Mul,
    And,
    Or,
    Xor,
}

/// `o` 是可结合可交换的整数二元运算：（种类，两个操作数）
fn kind_of(ssa: &SsaCfg<'_>, o: OpId) -> Option<(Kind, ValueId, ValueId)> {
    let op = ssa.op(o);
    let (k, a, b) = if let Some(x) = op.get::<llvm::AddOp>() {
        (Kind::Add, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::SubOp>() {
        // sub x, y 当作 x + (-y)：展开时 y 取反（见 reassociate_region）
        (Kind::Add, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::MulOp>() {
        (Kind::Mul, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::AndOp>() {
        (Kind::And, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::OrOp>() {
        (Kind::Or, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::XOrOp>() {
        (Kind::Xor, x.lhs, x.rhs)
    } else {
        return None;
    };
    // 只做标量整数（向量另说）
    width(ssa.value(op.result(0)).ty()).filter(|&w| w <= 64)?;
    Some((k, a, b))
}

/// `v` 由同种、同类型、只此一处用的 op 算出：树里的内部结点
fn interior(ssa: &SsaCfg<'_>, v: ValueId, k: Kind, ty: &Type<'_>) -> Option<OpId> {
    let d = ssa.value(v).defining_op()?;
    let (kd, _, _) = kind_of(ssa, d)?;
    (kd == k && ssa.value(v).uses().len() == 1 && ssa.value(v).ty() == ty).then_some(d)
}

fn reassociate_region(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    // 秩（同 LLVM getRank）：块按支配树先序给基础秩（每块隔 RANK_STEP），块参数取所在块的基础秩；纯运算的结果取操作数秩的
    // 最大值 + 1（依赖的值越晚算出来秩越高：sha1 的 rotl(a) 依赖上一轮刚算出的 a，比依赖 b / c / d 的 f 高）；读、调用等
    // 其余 op 取所在块的基础秩 + 块里的次序
    let mut rank: IdMap<ValueId, u32> = IdMap::default();
    let all: Vec<usize> = (0..cfg.blocks.len()).filter(|&b| cfg.reachable(b)).collect();
    let order = cfg.dom_order(&all);
    let mut base = 2u32;
    for &bi in &order {
        let b = cfg.blocks[bi];
        for &a in ssa.block(b).args() {
            rank.insert(a, base);
        }
        let mut pos = base;
        // 试验中（与常量最先加同一个开关 MLIRUNO_EXP_RCONST）：同 LLVM BuildRankMap，只有不可移动的指令（读、调用、alloca、
        // 除法 / 取余）按块里的次序依次加一；其余指令取操作数秩的最大值（至少是块的基础秩）+ 1。不然完全展开的 sha1 里
        // 每轮的消息字读按位置排、秩涨得比 a 的依赖链快，反倒最后加
        let llvm_rank = std::env::var_os("MLIRUNO_EXP_RCONST").is_some();
        for o in ssa.block(b).ops() {
            if llvm_rank {
                let x = ssa.op(o);
                let unmovable = x.is::<llvm::LoadOp>()
                    || x.is::<llvm::CallOp>()
                    || x.is::<llvm::AllocaOp>()
                    || x.is::<llvm::UDivOp>()
                    || x.is::<llvm::SDivOp>()
                    || x.is::<llvm::URemOp>()
                    || x.is::<llvm::SRemOp>()
                    || !x.regions().is_empty();
                let r = if unmovable {
                    pos += 1;
                    pos
                } else {
                    x.operands().iter().map(|&v| if cint(ssa, v).is_some() { 0 } else { rank.get(&v).copied().unwrap_or(1) }).max().unwrap_or(0).max(base) + 1
                };
                for &v in x.results() {
                    rank.insert(v, r);
                }
                continue;
            }
            pos += 1;
            let pure = kind_of(ssa, o).is_some()
                || ssa.op(o).is::<llvm::ShlOp>()
                || ssa.op(o).is::<llvm::LShrOp>()
                || ssa.op(o).is::<llvm::AShrOp>()
                || ssa.op(o).is::<llvm::SubOp>()
                || ssa.op(o).is::<llvm::ZExtOp>()
                || ssa.op(o).is::<llvm::TruncOp>()
                || ssa.op(o).data().name().starts_with("llvm.intr.fsh");
            let r = if pure {
                ssa.op(o).operands().iter().map(|&x| if cint(ssa, x).is_some() { 0 } else { rank.get(&x).copied().unwrap_or(1) }).max().unwrap_or(0) + 1
            } else {
                pos
            };
            for &v in ssa.op(o).results() {
                rank.insert(v, r);
            }
        }
        base = base.saturating_add(RANK_STEP);
    }
    let rank_of = |ssa: &SsaCfg<'_>, rank: &IdMap<ValueId, u32>, v: ValueId| -> u32 {
        if cint(ssa, v).is_some() {
            return 0;
        }
        match rank.get(&v) {
            Some(&k) => k,
            None => match ssa.value(v).def() {
                Def::Arg(..) => 1,
                _ => u32::MAX,
            },
        }
    };
    // 树根
    let mut roots: Vec<OpId> = Vec::new();
    for &bi in &order {
        for o in ssa.block(cfg.blocks[bi]).ops() {
            let Some((k, _, _)) = kind_of(ssa, o) else { continue };
            let res = ssa.op(o).result(0);
            let ty = ssa.value(res).ty().clone();
            let used_by_same = match ssa.value(res).uses() {
                [u] => kind_of(ssa, u.op).is_some_and(|(ku, _, _)| ku == k) && *ssa.value(ssa.op(u.op).result(0)).ty() == ty,
                _ => false,
            };
            if !used_by_same {
                roots.push(o);
            }
        }
    }
    for root in roots {
        if !ssa.op(root).exists() {
            continue;
        }
        let Some((k, a, b)) = kind_of(ssa, root) else { continue };
        let res = ssa.op(root).result(0);
        let ty: Type<'static> = mlircontext::IntoStatic::into_static(ssa.value(res).ty().clone());
        let Some(w) = width(&ty) else { continue };
        // 展开叶子（保持原来从左到右的次序；加法链里的叶子带符号：sub 的右边取反）
        let neg_root = ssa.op(root).is::<llvm::SubOp>();
        let mut leaves: Vec<(ValueId, bool)> = Vec::new();
        let mut inner: Vec<OpId> = Vec::new();
        let mut stack = alloc::vec![(b, neg_root), (a, false)];
        let mut too_many = false;
        while let Some((v, neg)) = stack.pop() {
            if let Some(d) = interior(ssa, v, k, &ty) {
                let (_, x, y) = kind_of(ssa, d).expect("interior 查过");
                let sub = ssa.op(d).is::<llvm::SubOp>();
                inner.push(d);
                stack.push((y, neg != sub));
                stack.push((x, neg));
            } else {
                leaves.push((v, neg));
            }
            if leaves.len() + stack.len() > MAX_LEAVES {
                too_many = true;
                break;
            }
        }
        if too_many || leaves.len() < 3 {
            continue;
        }
        // 常量合成一个（加法按符号）
        let consts: Vec<u64> = leaves.iter().filter_map(|&(v, neg)| cint(ssa, v).map(|c| if neg { c.wrapping_neg() } else { c })).collect();
        let mut rest: Vec<(ValueId, bool)> = leaves.iter().copied().filter(|&(v, _)| cint(ssa, v).is_none()).collect();
        // 没有正的非常数叶子（全是减项）：不动
        if !rest.iter().any(|&(_, neg)| !neg) {
            continue;
        }
        let folded = consts.iter().copied().reduce(|x, y| match k {
            Kind::Add => x.wrapping_add(y),
            Kind::Mul => x.wrapping_mul(y),
            Kind::And => x & y,
            Kind::Or => x | y,
            Kind::Xor => x ^ y,
        });
        let mut sorted = rest.clone();
        sorted.sort_by_key(|&(v, _)| rank_of(ssa, &rank, v));
        // 起头的要是加项：秩最低的加项挪到最前
        if let Some(p) = sorted.iter().position(|&(_, neg)| !neg) {
            let x = sorted.remove(p);
            sorted.insert(0, x);
        }
        // 已经是这个次序、常量也不多于一个且在最里层（第二个叶子，instcombine 把 `C + x` 规范成 `x + C`）：不动
        // 试验中：MLIRUNO_EXP_RCONST 设了常量放最里层，否则放最后
        let const_first = std::env::var_os("MLIRUNO_EXP_RCONST").is_some();
        let const_ok = if const_first { leaves.get(1).is_some_and(|&(v, _)| cint(ssa, v).is_some()) } else { cint(ssa, leaves.last().expect("非空").0).is_some() };
        let already = sorted == rest && consts.len() <= 1 && (consts.is_empty() || const_ok);
        if already {
            continue;
        }
        rest = sorted;
        let at = At::Before(root);
        let mut bld = Build::new(ssa, cx.dialects());
        let mk = |bld: &mut Build<'_, '_>, x: ValueId, y: ValueId, neg: bool| -> ValueId {
            let t = ty.clone();
            match k {
                Kind::Add if neg => bld.value(&llvm::SubOp { lhs: x, rhs: y, res: t, ..Default::default() }, at),
                Kind::Add => bld.value(&llvm::AddOp { lhs: x, rhs: y, res: t, ..Default::default() }, at),
                Kind::Mul => bld.value(&llvm::MulOp { lhs: x, rhs: y, res: t, ..Default::default() }, at),
                Kind::And => bld.value(&llvm::AndOp { lhs: x, rhs: y, res: t, ..Default::default() }, at),
                Kind::Or => bld.value(&llvm::OrOp { lhs: x, rhs: y, res: t, ..Default::default() }, at),
                Kind::Xor => bld.value(&llvm::XOrOp { lhs: x, rhs: y, res: t, ..Default::default() }, at),
            }
        };
        let mut items: Vec<(ValueId, bool)> = rest;
        if let Some(c) = folded.filter(|&c| !(k == Kind::Add && mask(c, w) == 0)) {
            let cv = bld.value(&llvm::ConstantOp { value: mlircontext::Attribute::Int { lit: mlircontext::Str::from(alloc::format!("{}", mask(c, w) as i64)), ty: Some(ty.clone()) }, res: ty.clone(), ..Default::default() }, at);
            // 常量秩最低、最先合进来（同 LLVM：秩高的最后加，常量在最里层）——sha1 每轮 K 先和 e + w 加好，
            // 依赖上一轮 a 的 rotl(a, 5) 最后一次加上，不再拖着 + K
            let at = if const_first { items.len().min(1) } else { items.len() };
            items.insert(at, (cv, false));
        }
        let Some((&(first, _), tail)) = items.split_first() else { continue };
        let mut acc = first;
        let mut acc_rank = rank_of(bld.ssa, &rank, first);
        for &(x, neg) in tail {
            let xr = rank_of(bld.ssa, &rank, x);
            acc = mk(&mut bld, acc, x, neg);
            // 新建的值也登记秩（操作数秩的最大值 + 1）：后面的树拿它当叶子时（sha1 的 f = b ^ c ^ d 先被重排过），
            // 不登记就按未知值算成最大、总排到最后。试验中：开关 MLIRUNO_EXP_RCONST
            acc_rank = acc_rank.max(xr).saturating_add(1);
            if const_first {
                rank.insert(acc, acc_rank);
            }
        }
        let ssa = bld.ssa;
        ssa.value_mut(res).replace_all_uses(acc);
        ssa.op_mut(root).erase();
        // 内部结点没人用了
        for d in inner {
            if ssa.op(d).exists() && !ssa.value(ssa.op(d).result(0)).has_uses() {
                ssa.op_mut(d).erase();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Reassociate::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// sha1 一轮：t = rotl(a) + e + f + w，rotl(a) 最晚算出来，最后加
    #[test]
    fn latest_operand_added_last() {
        let got = run(r#"llvm.func @rotl(i32) -> i32
llvm.func @f(%a: i32, %e: i32, %f: i32, %w: i32) -> i32 {
  %ra = llvm.call @rotl(%a) : (i32) -> i32
  %t1 = llvm.add %ra, %e : i32
  %t2 = llvm.add %t1, %f : i32
  %t3 = llvm.add %t2, %w : i32
  llvm.return %t3 : i32
}
"#);
        let last = got.lines().filter(|l| l.contains("llvm.add")).last().expect("有 add");
        let ra = got.lines().find(|l| l.contains("llvm.call @rotl")).and_then(|l| l.split('=').next()).map(str::trim).expect("rotl");
        assert!(last.contains(ra), "最后一次加的是 rotl(a)：{got}");
    }

    /// 加法链里的 sub：acc + (20 - pos) + b → ((acc + 20) - pos) + b（itoa_sum；常数并成一个、最先加，减项成 sub）
    #[test]
    fn sub_in_add_chain() {
        let got = run(r#"llvm.func @f(%acc: i64, %pos: i64, %b: i64) -> i64 {
  %c20 = llvm.mlir.constant(20 : i64) : i64
  %len = llvm.sub %c20, %pos : i64
  %t = llvm.add %acc, %len : i64
  %r = llvm.add %t, %b : i64
  llvm.return %r : i64
}
"#);
        let chain: Vec<&str> = got.lines().filter(|l| l.contains("llvm.add") || l.contains("llvm.sub")).collect();
        // 试验中：开关 MLIRUNO_EXP_RCONST 没开时常量放最后（去开关时删掉这一段）
        if std::env::var_os("MLIRUNO_EXP_RCONST").is_none() {
            assert!(got.contains("llvm.sub %arg0, %arg1"), "acc - pos：{got}");
            assert!(chain.last().is_some_and(|l| l.contains("llvm.add")) && got.contains("constant(20 : i64)"), "最后加常数 20：{got}");
            return;
        }
        assert_eq!(chain.len(), 3, "{got}");
        assert!(chain[0].contains("llvm.add %arg0, %") && got.contains("constant(20 : i64)"), "acc 先加常数 20：{got}");
        assert!(chain[1].contains("llvm.sub") && chain[1].contains("%arg1"), "再减 pos：{got}");
        assert!(chain[2].contains("llvm.add") && chain[2].contains("%arg2"), "最后加 b：{got}");
    }

    /// 常量合成一个：(x + 3) + (y + 4) → x + y + 7
    #[test]
    fn constants_folded() {
        let got = run(r#"llvm.func @f(%x: i64, %y: i64) -> i64 {
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %c4 = llvm.mlir.constant(4 : i64) : i64
  %a = llvm.add %x, %c3 : i64
  %b = llvm.add %y, %c4 : i64
  %s = llvm.add %a, %b : i64
  llvm.return %s : i64
}
"#);
        assert!(got.contains("constant(7 : i64)"), "{got}");
        assert_eq!(got.matches("llvm.add").count(), 2, "{got}");
    }
}
