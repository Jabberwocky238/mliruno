//! 改写之前的布局快照 [`LayoutSnapshot`]

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::xegpu::DistributeLayout as Layout;
use mlircontext::StaticSingleAssignment;

use super::{LayoutOps, XeGpuLayouts};

/// 改写前反推好的布局：各值（结果、块参数）与各操作数
#[derive(Default)]
pub(crate) struct LayoutSnapshot {
    vals: BTreeMap<ValueId, Layout>,
    opnds: BTreeMap<(OpId, usize), Layout>,
}

impl LayoutSnapshot {
    pub(crate) fn collect(ssa: &StaticSingleAssignment<'_>, ops: &[OpId]) -> Self {
        let mut ls = XeGpuLayouts::default();
        let mut info = Self::default();
        for &o in ops {
            let r = ssa.op(o);
            let mut vals: Vec<ValueId> = r.results().to_vec();
            for &reg in r.regions() {
                for &b in ssa.region(reg).blocks() {
                    vals.extend_from_slice(ssa.block(b).args());
                }
            }
            for v in vals {
                if let Some(l) = ls.value(ssa, v) {
                    info.vals.insert(v, l);
                }
            }
            for i in 0..r.operands().len() {
                if let Some(l) = ls.operand(ssa, o, i) {
                    info.opnds.insert((o, i), l);
                }
            }
        }
        info
    }

    pub(crate) fn val(&self, v: ValueId) -> Option<&Layout> {
        self.vals.get(&v)
    }

    pub(crate) fn opnd(&self, o: OpId, i: usize) -> Option<&Layout> {
        self.opnds.get(&(o, i))
    }

    /// 工作组级的值布局
    pub(crate) fn wg(&self, v: ValueId) -> Option<&Layout> {
        self.val(v).filter(|l| l.for_workgroup())
    }
}
