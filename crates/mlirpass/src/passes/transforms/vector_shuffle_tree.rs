//! `LowerVectorToFromElementsToShuffleTree`：只用 `vector.to_elements` 结果拼成的 `vector.from_elements` 换成一棵
//! `vector.shuffle` 二叉树（MLIR `LowerVectorToFromElementsToShuffleTree.cpp`）。
//!
//! 输入向量按在 `from_elements` 里首次出现的先后两两配对（奇数个时末一个与自己配），逐层合并；每个向量记它在最终结果里
//! 管的区间（首末位置），一层的宽度是该层最宽的区间，末层是结果长度；用不到的位置是 poison（-1）。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::vector;
use mlircontext::{Def, StaticSingleAssignment};

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// `to_elements` + `from_elements` → `shuffle` 树
pub struct LowerVectorToFromElementsToShuffleTree {
    driver: Canonicalize,
}

impl Default for LowerVectorToFromElementsToShuffleTree {
    fn default() -> Self {
        let mut driver = Canonicalize::new();
        let mut rules = RuleTable::new();
        rules.add(ShuffleTree);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl LowerVectorToFromElementsToShuffleTree {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LowerVectorToFromElementsToShuffleTree {
    fn name(&self) -> &str {
        "lower-vector-to-from-elements-to-shuffle-tree"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 闭区间（首末位置）
type Interval = (usize, usize);

/// 奇数个时把末一个再放一份
fn dup_last_if_odd<T: Clone>(v: &mut Vec<T>) {
    if v.len() % 2 != 0
        && let Some(x) = v.last().cloned()
    {
        v.push(x);
    }
}

/// 一维向量的长度
fn len1(ty: Ty) -> Option<usize> {
    match ty.dims()?.as_slice() {
        [d] => usize::try_from(*d).ok(),
        _ => None,
    }
}

struct ShuffleTree;

impl<'a> Rule<'a> for ShuffleTree {
    type Root = vector::FromElementsOp;

    fn rewrite(&self, r: &vector::FromElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        if rw.ssa().cfg().interners().legacy_type(r.dest).dims().is_none_or(|d| d.len() != 1) || Shaped::vector(rw.ssa().cfg().interners().legacy_type(r.dest)).is_ok_and(|v| v.is_scalable()) {
            return false;
        }
        let Some(out_len) = len1(rw.ssa().cfg().interners().legacy_type(r.dest)) else { return false };
        // 每个元素：（来源 to_elements 在 `defs` 中的序号，结果序号）
        let mut defs: Vec<OpId> = Vec::new();
        let mut elems: Vec<(usize, usize)> = Vec::new();
        for &e in &r.elements {
            let Def::Result(d, k) = ssa.value(e).def() else { return false };
            if !ssa.op(d).is::<vector::ToElementsOp>() {
                return false;
            }
            let i = defs.iter().position(|&x| x == d).unwrap_or_else(|| {
                defs.push(d);
                defs.len() - 1
            });
            elems.push((i, k as usize));
        }
        let Some(sources) = defs.iter().map(|&d| ssa.op(d).get::<vector::ToElementsOp>().map(|t| t.source)).collect::<Option<Vec<ValueId>>>() else { return false };
        let Some(in_lens) = sources.iter().map(|&s| len1(ssa.value(s).ty())).collect::<Option<Vec<usize>>>() else { return false };
        // 只有一个输入、原样转发：不必洗牌（交给折叠）
        if defs.len() == 1 && elems.iter().enumerate().all(|(i, &(_, k))| i == k) && elems.len() == in_lens[0] {
            return false;
        }
        let elem_ty = rw.ssa().cfg().interners().legacy_type(r.dest).element_type().clone();

        // 各层的区间与宽度
        let levels = 1 + (usize::BITS - (defs.len() - 1).leading_zeros()).max(1) as usize;
        let mut first: Vec<Interval> = vec![(usize::MAX, usize::MAX); defs.len()];
        for (i, &(d, _)) in elems.iter().enumerate() {
            if first[d].0 == usize::MAX {
                first[d].0 = i;
            }
            first[d].1 = i;
        }
        let mut order: Vec<usize> = (0..defs.len()).collect();
        dup_last_if_odd(&mut order);
        dup_last_if_odd(&mut first);
        let mut intervals = vec![first];
        for level in 1..levels {
            let prev = &intervals[level - 1];
            let mut cur: Vec<Interval> = prev.chunks(2).map(|p| (p[0].0, p[0].1.max(p[1].1))).collect();
            if level != levels - 1 {
                dup_last_if_odd(&mut cur);
            }
            intervals.push(cur);
        }
        let mut sizes = vec![0usize; levels];
        sizes[levels - 1] = out_len;
        for level in 1..levels - 1 {
            sizes[level] = intervals[level].iter().map(|(a, b)| b - a + 1).max().unwrap_or(1).max(1);
        }

        // 逐层建 shuffle
        let mut inputs: Vec<ValueId> = order.iter().map(|&d| sources[d]).collect();
        let mut masks: Vec<Vec<i64>> = Vec::new();
        for level in 0..levels - 1 {
            let n = sizes[level + 1];
            let iv = &intervals[level];
            dup_last_if_odd(&mut inputs);
            if level > 0 {
                dup_last_if_odd(&mut masks);
            }
            let mut outs = Vec::new();
            let mut out_masks = Vec::new();
            for i in (0..inputs.len()).step_by(2) {
                let (l, rr) = (iv[i], iv[i + 1]);
                let mut mask = vec![-1i64; n];
                if level == 0 {
                    let (d0, d1) = (order[i], order[i + 1]);
                    let w = in_lens[d0] as i64;
                    for (k, &(d, res)) in elems.iter().enumerate() {
                        if d == d0 {
                            mask[k - l.0] = res as i64;
                        } else if d == d1 {
                            mask[k - l.0] = res as i64 + w;
                        }
                    }
                } else {
                    let (lm, rm) = (&masks[i], &masks[i + 1]);
                    let same = inputs[i] == inputs[i + 1];
                    let w = lm.len();
                    let off = rr.0 - l.0;
                    for k in 0..w {
                        if lm[k] != -1 {
                            mask[k] = k as i64;
                        }
                        if !same && rm[k] != -1 && k + off < n {
                            mask[k + off] = (k + w) as i64;
                        }
                    }
                }
                let vector = Type::vector(&[n as i64], &[], elem_ty.clone());
                let vector_ty = rw.ssa().cfg().interners().legacy_ty(&vector);
                let s = rw.create_value(&vector::Shuffle { v1: inputs[i], v2: inputs[i + 1], mask: Attribute::dense_i64(&mask), vector: vector_ty, ..Default::default() }, op);
                outs.push(s);
                out_masks.push(mask);
            }
            inputs = outs;
            masks = out_masks;
        }
        let [v] = inputs[..] else { return false };
        rw.replace(op, &[v]);
        true
    }
}
