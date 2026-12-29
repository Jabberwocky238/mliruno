//! 沿 CFG 往上找"某处读某个位置时，最近的同址读写"：跨块读转发 / load PRE 用（GVN 的 available 走这里）
//!
//! 只读：不改 IR。"改得到"按别名层判断：声明了访存事实的写与读的位置 `alias != No`、访存不明的 op 按
//! [`FuncAlias::op_clobbers`]；同址由调用方给的 `same` 判断（同一个地址值、同一个基址同样下标的 gep 等）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;
use mlirformat::{Access, AccessKind, AccessResource, Dialects};

use super::{AliasResult, FuncAlias};
use crate::layout::PtrWidth;

/// 一处写
#[derive(Debug, Clone)]
pub(crate) enum Clobber {
    /// op 的一处声明了访存事实的写（含释放；没有地址的为不特定位置），以及那个 op（判断"到这里还没被捕获"用）
    Write(Access, OpId),
    /// 什么逃逸了的内存都可能写（这个 op 访存不明）
    Escaped(OpId),
}

/// op `o` 的写（不写为空）：访存不明、或有 volatile / 原子的访问时什么都可能改
pub(crate) fn clobbers(ctx: &Context, dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, o: OpId) -> Vec<Clobber> {
    let Some(acc) = dialects.mem_access(ctx, ssa, o) else { return vec![Clobber::Escaped(o)] };
    if acc.iter().any(|a| a.ordered) {
        return vec![Clobber::Escaped(o)];
    }
    acc.into_iter().filter(|a| matches!(a.kind, AccessKind::Write | AccessKind::Free) && a.resource == AccessResource::Memory).map(|a| Clobber::Write(a, o)).collect()
}

impl<P: PtrWidth> FuncAlias<P> {
    /// `cls` 里的写都改不到访问 `a` 的位置
    pub(crate) fn untouched(&self, ssa: &StaticSingleAssignment<'_>, cls: &[Clobber], a: &Access) -> bool {
        if cls.is_empty() {
            return true;
        }
        // `a` 的位置只算一次（原来对每个写都重算一遍：沿 gep 链走、物化 GEPOp、判基址——统筹采样 regex_lite release 的 gvn 里
        // FuncAlias::loc_at 累计 30%）；判断期间 IR 不变，结果相同
        let la = self.loc(ssa, a);
        cls.iter().all(|c| match c {
            Clobber::Write(w, o) => self.alias_with(ssa, w, None, a, Some(&la)) == AliasResult::No || self.uncaptured_write(ssa, w, None, *o, &la),
            // 调用那支不用"还没被捕获"（EARLYESC 只放宽写那支）：跨调用转发出来的值要活过调用，在环里就成环头块参数、多占一个
            // 被调者保存寄存器（统筹第十一轮 kern::map 1.026：phi_load_up 给环头加了两个块参数，多存一对 x27 / x28）；
            // regex epsilon_closure 挡路的是经别的指针的写，不是调用
            Clobber::Escaped(x) => !self.op_clobbers(ssa, *x, &la),
        })
    }
}

/// `a`、`b` 是同一个基址、同样下标（同样的元素类型）的 gep：算出同一个地址
pub(crate) fn same_gep(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId) -> bool {
    let (Some(x), Some(y)) = (ssa.value(a).defining::<llvm::GEPOp>(), ssa.value(b).defining::<llvm::GEPOp>()) else { return false };
    x.base == y.base && x.dynamic_indices == y.dynamic_indices && x.raw_constant_indices == y.raw_constant_indices && x.elem_type == y.elem_type
}

/// 往上找的着落
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reach {
    /// 同址同型的读的结果，或同址、写入值同型的写的值
    Value(ValueId),
    /// 先碰到了可能改到它的 op（没给读的访存事实时：任何写）
    Clobber,
    /// 走到了有多个前驱的块的块头（值要从各前驱分别找）
    Join(BlockId),
    /// 走到了没有前驱 / 不在给定块表里的块，或碰到 `stop`、绕回起点、走满 `max_up` 块
    Stop,
}

impl Reach {
    pub(crate) fn value(self) -> Option<ValueId> {
        match self {
            Reach::Value(v) => Some(v),
            _ => None,
        }
    }
}

/// 块 `p` 末尾读某位置（类型 `ty`、同址由 `same` 判断）时最近的着落：自下而上找同址同型的读、同址的写（写→读转发），
/// 先碰到可能写到它的 op 就是 [`Reach::Clobber`]；走到块头、块只有一个前驱时接着往上（单前驱链上的值支配 `p` 的末尾），
/// 至多 `max_up` 块。`cfg`：（块表、各块的前驱下标、不越过的块）。`at`：给了时（读的那处访存与别名分析），可能写内存的 op
/// 按位置判断，改不到这处的不算
#[allow(clippy::too_many_arguments)]
pub(crate) fn reaching<P: PtrWidth>(
    ctx: &Context,
    dialects: &Dialects,
    ssa: &StaticSingleAssignment<'_>,
    p: BlockId,
    same: &dyn Fn(ValueId) -> bool,
    ty: Ty,
    cfg: (&[BlockId], &[Vec<usize>], BlockId, &mlircontext::IdMap<BlockId, usize>),
    at: Option<(&Access, &FuncAlias<P>)>,
    max_up: usize,
) -> Reach {
    let mut b = p;
    for _ in 0..max_up {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for &o in ops.iter().rev() {
            if let Some(l) = ssa.op(o).get::<llvm::LoadOp>()
                && !l.volatile_
                && l.ordering.is_none()
                && same(l.addr)
                && ssa.cfg().interners().legacy_type(l.res) == ty
            {
                return Reach::Value(ssa.op(o).result(0));
            }
            if let Some(st) = ssa.op(o).get::<llvm::StoreOp>()
                && !st.volatile_
                && st.ordering.is_none()
                && same(st.addr)
                && ssa.value(st.value).ty() == ty
            {
                return Reach::Value(st.value);
            }
            let cls = clobbers(ctx, dialects, ssa, o);
            if !cls.is_empty() && !at.is_some_and(|(a, fa)| fa.untouched(ssa, &cls, a)) {
                return Reach::Clobber;
            }
        }
        let (blocks, preds, stop, idx) = cfg;
        // 块序号查表（原来每步 blocks.iter().position，块多的函数里是块数 × 步数）
        let Some(&i) = idx.get(&b) else { return Reach::Stop };
        match preds[i].as_slice() {
            [q] => {
                b = blocks[*q];
                if b == stop || b == p {
                    return Reach::Stop;
                }
            }
            [] => return Reach::Stop,
            _ => return Reach::Join(b),
        }
    }
    Reach::Stop
}
