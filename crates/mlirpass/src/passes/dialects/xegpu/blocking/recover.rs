//! 布局反推（MLIR `recoverTemporaryLayouts` + `getDistributeLayoutAttr`）：锚点 op（`load_nd`、`store_nd`、
//! `prefetch_nd`、`dpas`、`convert_layout` 等）自带布局；其余值的布局取第一个带布局的使用点，普通 op 的操作数
//! 再从结果布局推回去；`scf.for` 的迭代参数、`scf.yield` 的操作数随循环结果与块参数走。
//!
//! 上游把推出来的布局临时写成 `layout_operand_*` / `layout_result_*` 属性，用完再删；这里不改 IR，按需算、记下来。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{OpId, Type, ValueId};
use mlirformat::dialects::{scf, xegpu};
use mlirformat::{Def, SsaCfg};

use super::super::common::fixed_dims;
use super::super::layout::{Layout, TensorDesc};

fn of(a: Option<&mlircontext::Attribute<'_>>) -> Option<Layout> {
    a.and_then(Layout::of_attr)
}

/// 锚点 op 的结果布局；不是锚点时为 `None`
fn anchor_result(ssa: &SsaCfg<'_>, op: OpId) -> Option<Option<Layout>> {
    let r = ssa.op(op);
    if let Some(l) = r.get::<xegpu::LoadNdOp>() {
        return Some(of(l.layout.as_ref()));
    }
    if let Some(d) = r.get::<xegpu::DpasOp>() {
        return Some(of(d.layout_cd.as_ref()));
    }
    if let Some(c) = r.get::<xegpu::ConvertLayoutOp>() {
        return Some(Layout::of_attr(&c.target_layout));
    }
    if r.is::<xegpu::StoreNdOp>() || r.is::<xegpu::PrefetchNdOp>() || anchor_name(r.name()) {
        return Some(None);
    }
    None
}

/// 暂不展开、但仍是锚点的 op（布局不往外推）
fn anchor_name(name: &str) -> bool {
    matches!(
        name,
        "xegpu.prefetch" | "xegpu.load" | "xegpu.store" | "xegpu.atomic_rmw" | "xegpu.load_matrix" | "xegpu.store_matrix" | "xegpu.dpas_mx"
    )
}

/// 锚点 op 第 `idx` 个操作数的布局；不是锚点时为 `None`
fn anchor_operand(ssa: &SsaCfg<'_>, op: OpId, idx: usize) -> Option<Option<Layout>> {
    let r = ssa.op(op);
    if let Some(d) = r.get::<xegpu::DpasOp>() {
        return Some(match idx {
            0 => of(d.layout_a.as_ref()),
            1 => of(d.layout_b.as_ref()),
            2 => of(d.layout_cd.as_ref()),
            _ => None,
        });
    }
    if let Some(c) = r.get::<xegpu::ConvertLayoutOp>() {
        return Some(Layout::of_attr(&c.input_layout));
    }
    if let Some(l) = r.get::<xegpu::LoadNdOp>() {
        return Some(if idx == 0 { of(l.layout.as_ref()) } else { None });
    }
    if let Some(p) = r.get::<xegpu::PrefetchNdOp>() {
        return Some(if idx == 0 { of(p.layout.as_ref()) } else { None });
    }
    if let Some(s) = r.get::<xegpu::StoreNdOp>() {
        return Some(if idx < 2 { of(s.layout.as_ref()) } else { None });
    }
    anchor_name(r.name()).then_some(None)
}

/// 描述符类型自带的布局
fn tdesc_layout(ty: &Type<'_>) -> Option<Layout> {
    TensorDesc::parse(ty)?.layout
}

fn is_vector(ty: &Type<'_>) -> bool {
    fixed_dims(ty).is_some()
}

/// 各值、各操作数的布局（算过的记下来）
#[derive(Default)]
pub(super) struct Layouts {
    values: BTreeMap<ValueId, Option<Layout>>,
    busy: Vec<ValueId>,
}

impl Layouts {
    /// 值的布局（MLIR `getDistributeLayoutAttr(Value)`）
    pub(super) fn value(&mut self, ssa: &SsaCfg<'_>, v: ValueId) -> Option<Layout> {
        if let Some(l) = self.values.get(&v) {
            return l.clone();
        }
        // 环（循环体里的使用点又回到自己）：这条路推不出
        if self.busy.contains(&v) {
            return None;
        }
        self.busy.push(v);
        let l = self.compute(ssa, v);
        self.busy.retain(|&x| x != v);
        self.values.insert(v, l.clone());
        l
    }

    fn compute(&mut self, ssa: &SsaCfg<'_>, v: ValueId) -> Option<Layout> {
        let ty = ssa.value(v).ty().clone();
        match ssa.value(v).def() {
            Def::Result(op, i) => {
                if let Some(l) = anchor_result(ssa, op) {
                    return if i == 0 { l } else { None };
                }
                self.from_uses(ssa, v).or_else(|| tdesc_layout(&ty))
            }
            Def::Arg(b, i) => {
                let looped = ssa.block(b).parent_op().is_some_and(|p| ssa.op(p).is::<scf::For>());
                if looped && i > 0 {
                    return self.from_uses(ssa, v).or_else(|| tdesc_layout(&ty));
                }
                tdesc_layout(&ty)
            }
            Def::Forward => None,
        }
    }

    /// 第一个带布局的使用点（MLIR `getLayoutFromUsePoints`）
    fn from_uses(&mut self, ssa: &SsaCfg<'_>, v: ValueId) -> Option<Layout> {
        let uses: Vec<(OpId, usize)> = ssa.value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        uses.into_iter().find_map(|(op, idx)| self.operand(ssa, op, idx))
    }

    /// 操作数的布局（MLIR `getDistributeLayoutAttr(OpOperand)`，含反推出来的临时布局）
    pub(super) fn operand(&mut self, ssa: &SsaCfg<'_>, op: OpId, idx: usize) -> Option<Layout> {
        if let Some(l) = anchor_operand(ssa, op, idx) {
            return l;
        }
        let r = ssa.op(op);
        let v = r.operand(idx);
        let ty = ssa.value(v).ty().clone();
        if !is_vector(&ty) && TensorDesc::parse(&ty).is_none() {
            return None;
        }
        // 循环的迭代初值：取对应块参数的布局
        if r.is::<scf::For>() {
            let body = ssa.region(r.region(0)).blocks().first().copied()?;
            let k = idx.checked_sub(3)?;
            let arg = *ssa.block(body).args().get(k + 1)?;
            return self.value(ssa, arg);
        }
        // `scf.yield`：循环结果的使用点，再看块参数
        if r.is::<scf::YieldOp>() {
            let parent = r.parent_op()?;
            if !ssa.op(parent).is::<scf::For>() {
                return None;
            }
            let res = *ssa.op(parent).results().get(idx)?;
            if let Some(l) = self.value(ssa, res) {
                return Some(l);
            }
            let body = ssa.region(ssa.op(parent).region(0)).blocks().first().copied()?;
            let arg = *ssa.block(body).args().get(idx + 1)?;
            return self.value(ssa, arg);
        }
        // 普通 op：只推向量操作数，从唯一结果的布局推回来（形状相同即同一布局）
        if !is_vector(&ty) || r.results().len() != 1 || !r.regions().is_empty() {
            return None;
        }
        let res = r.result(0);
        let res_ty = ssa.value(res).ty().clone();
        let l = self.value(ssa, res)?;
        (fixed_dims(&res_ty) == fixed_dims(&ty)).then_some(l)
    }
}
