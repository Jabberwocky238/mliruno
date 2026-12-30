//! 布局反推（MLIR `recoverTemporaryLayouts` + `getDistributeLayoutAttr`）：锚点 op（`load_nd`、`store_nd`、
//! `prefetch_nd`、`dpas`、`convert_layout` 等）自带布局；其余值的布局取第一个带布局的使用点，普通 op 的操作数
//! 再从结果布局推回去；`scf.for` 的迭代参数、`scf.yield` 的操作数随循环结果与块参数走。
//!
//! 上游把推出来的布局临时写成 `layout_operand_*` / `layout_result_*` 属性，用完再删；这里不改 IR，按需算、记下来。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{Dim, OpId, Ty, ValueId, Context, Attr, TypeTrait};
use mlirformat::{Shaped, Const};
use mlirformat::dialects::{scf, vector, xegpu};
use mlircontext::{Def, StaticSingleAssignment};

use mlirformat::dialects::xegpu::{DistributeLayout as Layout, TensorDesc};

mod ops;
mod snapshot;

pub(crate) use ops::{tile_offsets, LayoutOps};
pub(crate) use snapshot::LayoutSnapshot;

fn of(ctx: &Context, a: Option<Attr>) -> Option<Layout> {
    a.and_then(|a| Layout::of(a, ctx))
}

/// 锚点 op 的结果布局；不是锚点时为 `None`
fn anchor_result(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Option<Layout>> {
    let ctx = ssa.ctx();
    let r = ssa.op(op);
    if let Some(l) = r.get::<xegpu::LoadNdOp>() {
        return Some(of(ctx, l.layout));
    }
    if let Some(d) = r.get::<xegpu::DpasOp>() {
        return Some(of(ctx, d.layout_cd));
    }
    if let Some(d) = r.get::<xegpu::DpasMxOp>() {
        return Some(of(ctx, d.layout_cd));
    }
    if let Some(c) = r.get::<xegpu::ConvertLayoutOp>() {
        return Some(Layout::of(c.target_layout, ctx));
    }
    if let Some(l) = r.get::<xegpu::LoadGatherOp>() {
        return Some(of(ctx, l.layout));
    }
    if let Some(l) = r.get::<xegpu::LoadMatrixOp>() {
        return Some(of(ctx, l.layout));
    }
    if r.is::<xegpu::StoreNdOp>() || r.is::<xegpu::PrefetchNdOp>() || anchor_name(r.name()) {
        return Some(None);
    }
    None
}

/// 锚点 op（自带布局，MLIR `AnchorLayoutInterface`）
pub(crate) fn is_layout_anchor(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    anchor_result(ssa, op).is_some()
}

/// 暂不展开、但仍是锚点的 op（布局不往外推）
fn anchor_name(name: &str) -> bool {
    matches!(
        name,
        "xegpu.prefetch" | "xegpu.store" | "xegpu.atomic_rmw" | "xegpu.store_matrix"
    )
}

/// 锚点 op 第 `idx` 个操作数的布局；不是锚点时为 `None`
fn anchor_operand(ssa: &StaticSingleAssignment<'_>, op: OpId, idx: usize) -> Option<Option<Layout>> {
    let ctx = ssa.ctx();
    let r = ssa.op(op);
    if let Some(d) = r.get::<xegpu::DpasOp>() {
        return Some(match idx {
            0 => of(ctx, d.layout_a),
            1 => of(ctx, d.layout_b),
            2 => of(ctx, d.layout_cd),
            _ => None,
        });
    }
    if let Some(d) = r.get::<xegpu::DpasMxOp>() {
        // a、b、[acc]、[scale_a]、[scale_b] 依次
        let mut ls = alloc::vec![d.layout_a.as_ref(), d.layout_b.as_ref()];
        if d.acc.is_some() {
            ls.push(d.layout_cd.as_ref());
        }
        if d.scale_a.is_some() {
            ls.push(d.layout_a_scale.as_ref());
        }
        if d.scale_b.is_some() {
            ls.push(d.layout_b_scale.as_ref());
        }
        return Some(ls.get(idx).copied().flatten().and_then(|a| Layout::of(*a, ctx)));
    }
    if let Some(c) = r.get::<xegpu::ConvertLayoutOp>() {
        return Some(Layout::of(c.input_layout, ctx));
    }
    if let Some(l) = r.get::<xegpu::LoadNdOp>() {
        return Some(if idx == 0 { of(ctx, l.layout) } else { None });
    }
    if let Some(p) = r.get::<xegpu::PrefetchNdOp>() {
        return Some(if idx == 0 { of(ctx, p.layout) } else { None });
    }
    if let Some(s) = r.get::<xegpu::StoreNdOp>() {
        return Some(if idx < 2 { of(ctx, s.layout) } else { None });
    }
    if let Some(l) = r.get::<xegpu::LoadGatherOp>() {
        let layout = of(ctx, l.layout);
        return Some(if idx >= 1 && chunk_size(ctx, l.chunk_size) > 1 { layout.and_then(|x| x.drop_last_dim()) } else { layout });
    }
    if let Some(s) = r.get::<xegpu::StoreScatterOp>() {
        let layout = of(ctx, s.layout);
        return Some(if idx >= 2 && chunk_size(ctx, s.chunk_size) > 1 { layout.and_then(|x| x.drop_last_dim()) } else { layout });
    }
    if let Some(l) = r.get::<xegpu::LoadMatrixOp>() {
        return Some(if idx == 0 { of(ctx, l.layout) } else { None });
    }
    if let Some(s) = r.get::<xegpu::StoreMatrixOp>() {
        return Some(if idx < 2 { of(ctx, s.layout) } else { None });
    }
    anchor_name(r.name()).then_some(None)
}

/// `chunk_size`（缺省 1）
pub(crate) fn chunk_size(ctx: &Context, a: Option<Attr>) -> i64 {
    a.and_then(|a| ctx.attr_data(a).as_i64()).and_then(|v| i64::try_from(v).ok()).unwrap_or(1)
}

/// 描述符类型自带的布局
fn tdesc_layout(ctx: &Context, ty: Ty) -> Option<Layout> {
    TensorDesc::of(ty, ctx)?.layout
}

fn is_vector(ctx: &Context, ty: Ty) -> bool {
    fixed_vector_dims(ctx, ty).is_some()
}

/// 各值、各操作数的布局（算过的记下来）
#[derive(Default)]
pub(crate) struct XeGpuLayouts {
    values: BTreeMap<ValueId, Option<Layout>>,
    busy: Vec<ValueId>,
}

impl XeGpuLayouts {
    /// 值的布局（MLIR `getDistributeLayoutAttr(Value)`）
    pub(crate) fn value(&mut self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Layout> {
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

    fn compute(&mut self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Layout> {
        let ctx = ssa.ctx();
        let ty = ssa.value(v).ty();
        match ssa.value(v).def() {
            Def::Result(op, i) => {
                if let Some(l) = anchor_result(ssa, op) {
                    return if i == 0 { l } else { None };
                }
                self.from_uses(ssa, v).or_else(|| tdesc_layout(ctx, ty))
            }
            Def::Arg(b, i) => {
                let parent = ssa.block(b).parent_op();
                let looped = parent.is_some_and(|p| ssa.op(p).is::<scf::For>());
                if (looped && i > 0) || parent.is_some_and(|p| ssa.op(p).is::<scf::While>()) {
                    return self.from_uses(ssa, v).or_else(|| tdesc_layout(ctx, ty));
                }
                tdesc_layout(ctx, ty)
            }
            Def::Forward(_) => None,
        }
    }

    /// 第一个带布局的使用点（MLIR `getLayoutFromUsePoints`）
    fn from_uses(&mut self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Layout> {
        let uses: Vec<(OpId, usize)> = ssa.value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        uses.into_iter().find_map(|(op, idx)| self.operand(ssa, op, idx))
    }

    /// 操作数的布局（MLIR `getDistributeLayoutAttr(OpOperand)`，含反推出来的临时布局）
    pub(crate) fn operand(&mut self, ssa: &StaticSingleAssignment<'_>, op: OpId, idx: usize) -> Option<Layout> {
        let ctx = ssa.ctx();
        if let Some(l) = anchor_operand(ssa, op, idx) {
            return l;
        }
        let r = ssa.op(op);
        let v = r.operands()[idx];
        let ty = ssa.value(v).ty();
        if !is_vector(ctx, ty) && TensorDesc::of(ty, ctx).is_none() {
            return None;
        }
        // `scf.while` 的初值：取前块对应参数的布局
        if let Some(w) = r.get::<scf::While>() {
            let before = ssa.region(w.before).blocks().first().copied()?;
            let arg = *ssa.block(before).args().get(idx)?;
            return self.value(ssa, arg);
        }
        // `scf.condition` 的参数：取 `scf.while` 结果，再看后块参数
        if r.is::<scf::ConditionOp>() {
            let k = idx.checked_sub(1)?;
            let w = r.parent_op()?;
            let res = *ssa.op(w).results().get(k)?;
            if let Some(l) = self.value(ssa, res) {
                return Some(l);
            }
            let after = ssa.op(w).get::<scf::While>().and_then(|x| ssa.region(x.after).blocks().first().copied())?;
            let arg = *ssa.block(after).args().get(k)?;
            return self.value(ssa, arg);
        }
        // 循环的迭代初值：取对应块参数的布局
        if r.is::<scf::For>() {
            let body = ssa.region(r.regions()[0]).blocks().first().copied()?;
            let k = idx.checked_sub(3)?;
            let arg = *ssa.block(body).args().get(k + 1)?;
            return self.value(ssa, arg);
        }
        // `scf.yield`：循环结果的使用点，再看块参数
        if r.is::<scf::YieldOp>() {
            let parent = r.parent_op()?;
            if ssa.op(parent).is::<scf::If>() {
                let res = *ssa.op(parent).results().get(idx)?;
                return self.value(ssa, res);
            }
            // `scf.while` 后块的 `scf.yield`：流回前块参数
            if let Some(w) = ssa.op(parent).get::<scf::While>() {
                let before = ssa.region(w.before).blocks().first().copied()?;
                let arg = *ssa.block(before).args().get(idx)?;
                return self.value(ssa, arg);
            }
            if !ssa.op(parent).is::<scf::For>() {
                return None;
            }
            let res = *ssa.op(parent).results().get(idx)?;
            if let Some(l) = self.value(ssa, res) {
                return Some(l);
            }
            let body = ssa.region(ssa.op(parent).regions()[0]).blocks().first().copied()?;
            let arg = *ssa.block(body).args().get(idx + 1)?;
            return self.value(ssa, arg);
        }
        // 普通 op：只推向量操作数，从唯一结果的布局推回来（MLIR `inferSourceLayoutFromResultForNonAnchorOp`）
        let single = r.results().len() == 1 || r.is::<vector::DeinterleaveOp>();
        if !is_vector(ctx, ty) || !single || !r.regions().is_empty() {
            return None;
        }
        let res = r.results()[0];
        let res_ty = ssa.value(res).ty();
        let l = self.value(ssa, res)?;
        infer_source(ssa, op, idx, l, res_ty, ty)
    }
}

fn ints(ctx: &Context, a: Attr) -> Vec<i64> {
    Const::ints_of(ctx, a).unwrap_or_default()
}

/// 从结果布局推操作数布局
fn infer_source(ssa: &StaticSingleAssignment<'_>, op: OpId, idx: usize, res: Layout, res_ty: Ty, src_ty: Ty) -> Option<Layout> {
    let ctx = ssa.ctx();
    let r = ssa.op(op);
    if r.is::<vector::MultiDimReductionOp>() {
        // 结果是切掉归约维的切片布局，源就是它的父布局；累加值同结果
        return match (idx, res) {
            (0, Layout::Slice(parent, _)) => Some(*parent),
            (1, l) => Some(l),
            _ => None,
        };
    }
    if let Some(t) = r.get::<vector::TransposeOp>() {
        let perm = ints(ctx, t.permutation);
        let mut inv = alloc::vec![0i64; perm.len()];
        for (i, &p) in perm.iter().enumerate() {
            *inv.get_mut(usize::try_from(p).ok()?)? = i as i64;
        }
        return res.transpose_dims(&inv);
    }
    if r.is::<vector::BroadcastOp>() {
        // MLIR `inferBroadcastSourceLayout`
        let (rs, ss) = (fixed_vector_dims(ctx, res_ty)?, fixed_vector_dims(ctx, src_ty)?);
        let diff = rs.len().checked_sub(ss.len())?;
        let bcast: Vec<i64> = (diff..rs.len()).filter(|&i| ss[i - diff] == 1 && rs[i] != 1).map(|i| i as i64).collect();
        let mut l = if bcast.is_empty() { res } else { res.set_unit_dim_data(&bcast)? };
        if diff > 0 {
            let outer_unit = rs[..diff].iter().all(|&d| d == 1);
            let dims: Vec<i64> = if bcast.len() == diff && outer_unit { bcast } else { (0..diff as i64).collect() };
            l = l.slice(&dims);
        }
        return Some(l);
    }
    if r.is::<vector::ExtractStridedSliceOp>() {
        return Some(res);
    }
    if r.is::<vector::ShapeCastOp>() {
        // 只是添了大小 1 的维：切掉这些维（MLIR `inferShapeCastSourceLayout` 用例 1）
        let (rs, ss) = (fixed_vector_dims(ctx, res_ty)?, fixed_vector_dims(ctx, src_ty)?);
        if rs == ss {
            return Some(res);
        }
        let mut expanded = Vec::new();
        let mut k = 0;
        for (i, &d) in rs.iter().enumerate() {
            if k < ss.len() && ss[k] == d {
                k += 1;
            } else if d == 1 {
                expanded.push(i as i64);
            } else {
                return None;
            }
        }
        return (k == ss.len()).then(|| res.slice(&expanded));
    }
    if r.is::<vector::BitCastOp>() {
        let (rb, sb) = (ctx.bit_width(ctx.elem(res_ty))? as i64, ctx.bit_width(ctx.elem(src_ty))? as i64);
        return if sb <= rb { res.map_last_data(|x| x * (rb / sb)) } else { res.map_last_data(|x| x / (sb / rb)) };
    }
    if r.is::<vector::InterleaveOp>() {
        return res.map_last_data(|x| x / 2);
    }
    if r.is::<vector::DeinterleaveOp>() {
        return res.map_last_data(|x| x * 2);
    }
    // 逐元素 op 等：形状相同即同一布局
    (fixed_vector_dims(ctx, res_ty) == fixed_vector_dims(ctx, src_ty)).then_some(res)
}

/// 定长向量的各维；有可伸缩维时为 `None`
pub(crate) fn fixed_vector_dims(ctx: &Context, ty: Ty) -> Option<Vec<i64>> {
    let s = Shaped::vector(ty, ctx)?;
    let dims = s.shape.as_ref()?;
    if dims.iter().any(|d| matches!(d, Dim::Scalable(_))) {
        return None;
    }
    Some(dims.iter().map(Shaped::dim_len).collect())
}
