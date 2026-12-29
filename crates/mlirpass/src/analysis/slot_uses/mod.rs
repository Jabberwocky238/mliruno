//! 栈槽上的读写 [`SlotUses`]：按槽缓存，供按访问类型、宽度决定怎么拆的 pass 查询。

use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlircontext::StaticSingleAssignment;

use super::{decompose, root_alloca, uses_of, UseKind};
use crate::layout::{fixed_vector, size_of, LlvmLayout, PtrWidth, P64};

/// 槽上的一次读写：相对槽的偏移、类型、字节数
type SlotUse = (Option<i64>, Ty, Option<u64>);

/// 槽 → 它上面的读写，按 `uses_of` 的次序。读写变了的槽由改的人从 `slots` 里删掉
#[derive(Default)]
pub(crate) struct SlotUses {
    pub(crate) slots: mlircontext::IdMap<OpId, Vec<SlotUse>>,
}

impl SlotUses {
    fn of<P: PtrWidth>(&mut self, ssa: &StaticSingleAssignment<'_>, slot: OpId) -> &[SlotUse] {
        let ctx = ssa.ctx();
        self.slots.entry(slot).or_insert_with(|| {
            let l = LlvmLayout::<P>::new();
            uses_of(ssa, ssa.op(slot).results()[0], &l)
                .into_iter()
                .filter_map(|u| match u.kind {
                    UseKind::Load { ty, .. } | UseKind::Store { ty, .. } => {
                        let n = size_of(ctx, &l, ty);
                        Some((u.off, ty, n))
                    }
                    _ => None,
                })
                .collect()
        })
    }

    /// 地址 `p` 处 `size` 字节的向量读写用的类型
    pub(crate) fn vector_at<P: PtrWidth>(&mut self, ssa: &StaticSingleAssignment<'_>, p: ValueId, size: u64) -> Option<Ty> {
        let ctx = ssa.ctx();
        let (base, off) = decompose(ssa, p);
        let root = root_alloca(ssa, base)?;
        self.of::<P>(ssa, root).iter().find(|(o, t, n)| *o == Some(off) && *n == Some(size) && fixed_vector(ctx, *t).is_some()).map(|(_, t, _)| t.clone())
    }

    /// 地址 `p`（落在 alloca 上、常量偏移）起 `bits` 位的这一段里，槽上有比它窄的读写
    pub(crate) fn narrower_within(&mut self, ssa: &StaticSingleAssignment<'_>, p: ValueId, bits: u32) -> bool {
        let Some(root) = root_alloca(ssa, p) else { return false };
        let (_, off) = decompose(ssa, p);
        let end = off + i64::from(bits / 8);
        self.of::<P64>(ssa, root).iter().any(|(at, _, n)| matches!((at, n), (Some(at), Some(n)) if n * 8 < u64::from(bits) && *at >= off && at + *n as i64 <= end))
    }

    /// 槽 `slot` 上的读写都是整数（没有向量 / 浮点 / 指针）
    pub(crate) fn int_only(&mut self, ssa: &StaticSingleAssignment<'_>, slot: OpId) -> bool {
        let ctx = ssa.ctx();
        self.of::<P64>(ssa, slot).iter().all(|(_, t, _)| matches!(ctx.ty_data(*t), TypeData::Integer { .. }))
    }

    /// 槽 `slot` 上有没有比 `bits` 位窄的读写
    pub(crate) fn has_narrower(&mut self, ssa: &StaticSingleAssignment<'_>, slot: OpId, bits: u32) -> bool {
        let ctx = ssa.ctx();
        self.of::<P64>(ssa, slot).iter().any(|(_, t, _)| match ctx.ty_data(*t) {
            TypeData::Integer { width, .. } => *width < bits,
            TypeData::Float(_) => 64 < bits,
            _ => false,
        })
    }
}
