//! create_mem_desc 与 load_matrix / store_matrix（上游 `CreateMemDescOpPattern`、`LoadStoreMatrixToXeVMPattern`）：
//! 共享内存基址（i32）加按 `mem_layout` 算出的线性偏移（同上游 `MemDescType::getLinearOffsets`）

use mlirformat::Shaped;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, TypeTrait, Context};
use mlircontext::At;
use mlirformat::dialects::{arith, llvm, xegpu, xevm};

use crate::passes::conversions::Build;
use super::{Conv, Ofr, bits, mixed, vec_of};
use crate::passes::dialects::xegpu_chip;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId) -> bool {
    let ctx = &b.ssa.ctx().clone();
    if let Some(r) = b.ssa.op(o).get::<xegpu::CreateMemDescOp>() {
        let v = c.operand(b, r.source);
        c.map.insert(b.ssa.op(o).results()[0], v);
        c.dead.push(o);
        return true;
    }
    let (desc, offsets, data, res, block_io) = if let Some(r) = b.ssa.op(o).get::<xegpu::LoadMatrixOp>() {
        (r.mem_desc, mixed(Some(&r.const_offsets), &r.offsets), None, Some(r.res.clone()), r.subgroup_block_io)
    } else if let Some(r) = b.ssa.op(o).get::<xegpu::StoreMatrixOp>() {
        (r.mem_desc, mixed(Some(&r.const_offsets), &r.offsets), Some(r.data), None, r.subgroup_block_io)
    } else {
        return false;
    };
    if offsets.is_empty() {
        return false;
    }
    let Some(layout) = MemStrides::of(ctx, b.ty(desc)) else { return false };
    let base = c.operand(b, desc);
    let data = data.map(|d| c.operand(b, d));
    let data_ty = match (&res, data) {
        (Some(t), _) => if Shaped::of(*t, ctx).and_then(|s| s.shape).is_some() { vec_of(ctx, super::lanes(ctx, *t), ctx.elem(*t).clone()) } else { t.clone() },
        (None, Some(d)) => b.ty(d),
        _ => return false,
    };
    let elem = if Shaped::of(data_ty, ctx).and_then(|s| s.shape).is_some() { ctx.elem(data_ty).clone() } else { data_ty.clone() };
    let eb = bits(ctx, elem);
    if eb % 8 != 0 {
        return false;
    }
    let at = At::Before(o);
    let lin = layout.linear(b, &offsets, at);
    let out_ty = mlircontext::Ty::I32;
    let lin = b.value(&arith::IndexCastUI { input: lin, out: out_ty, ..Default::default() }, at);
    let h_result = mlircontext::Ty::I32;
    let size = b.value(&arith::Constant { value: ctx.attr(AttrData::int((eb / 8).into(), Some(Ty::I32))), result: h_result, ..Default::default() }, at);
    let result_ty = mlircontext::Ty::I32;
    let off = b.value(&arith::MulI { lhs: lin, rhs: size, result: result_ty, ..Default::default() }, at);
    let result_ty = mlircontext::Ty::I32;
    let addr = b.value(&arith::AddI { lhs: base, rhs: off, result: result_ty, ..Default::default() }, at);
    let h_res = mlirformat::Cursor::fixed_type(ctx, "!llvm.ptr<3>");
    let ptr = b.value(&llvm::IntToPtrOp { arg: addr, res: h_res, ..Default::default() }, at);
    if block_io {
        let n = Shaped::of(data_ty, ctx).and_then(|s| s.shape).map_or(1, |_| super::lanes(ctx, data_ty));
        let int_ty = vec_of(ctx, n, ctx.int(eb as u32));
        let vec_ty = if Shaped::of(data_ty, ctx).and_then(|s| s.shape).is_some() { data_ty.clone() } else { vec_of(ctx, 1, data_ty.clone()) };
        match data {
            None => {
                let mut v = b.value(&xevm::BlockLoadOp { ptr, res: int_ty, ..Default::default() }, at);
                if int_ty != vec_ty {
                    v = b.value(&mlirformat::dialects::vector::BitCastOp { source: v, result: vec_ty, ..Default::default() }, at);
                }
                Conv::replace(b, o, v);
            }
            Some(d) => {
                let result_ty = int_ty;
                let d = if vec_ty != int_ty { b.value(&mlirformat::dialects::vector::BitCastOp { source: d, result: result_ty, ..Default::default() }, at) } else { d };
                b.op(&xevm::BlockStoreOp { ptr, val: d, ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            }
        }
        return true;
    }
    if !matches!(xegpu_chip(b.ssa, o).as_deref(), Some("pvc" | "bmg" | "cri")) {
        return false;
    }
    match (data, res) {
        (None, Some(t)) => {
            let lt = c.convert(ctx, t).unwrap_or(t);
            let h_res = lt;
            let v = b.value(&llvm::LoadOp { addr: ptr, res: h_res, ..Default::default() }, at);
            Conv::replace(b, o, v);
        }
        (Some(d), _) => {
            b.op(&llvm::StoreOp { value: d, addr: ptr, ..Default::default() }, at);
            b.ssa.op_mut(o).erase();
        }
        _ => return false,
    }
    true
}

/// `!xegpu.mem_desc<..>` 的形状、步长与分块
struct MemStrides {
    shape: Vec<i64>,
    strides: Vec<i64>,
    block: Vec<i64>,
}

impl MemStrides {
    /// 读 `!xegpu.mem_desc`（形状须是静态的）；没写 `stride` / `block` 时取行主序步长 / 整块
    fn of(ctx: &Context, t: Ty) -> Option<Self> {
        let d = xegpu::MemDesc::of(t, ctx).filter(|d| !d.shape.contains(&Shaped::DYNAMIC))?;
        let strides = d.layout_ints(ctx, "stride").unwrap_or_else(|| d.shape[1..].iter().copied().chain([1]).collect());
        let block = d.layout_ints(ctx, "block").unwrap_or_else(|| d.shape.clone());
        Some(Self { shape: d.shape, strides, block })
    }

    /// 分块后的步长（外层块步长接内层块步长，同上游 `getStrideShape`）
    fn blocked_strides(&self) -> Vec<i64> {
        let n = self.strides.len();
        let mut perm: Vec<usize> = (0..n).collect();
        perm.sort_by_key(|&i| self.strides[i]);
        let mut inner = alloc::vec![0i64; n];
        inner[perm[0]] = 1;
        for i in 1..n {
            inner[perm[i]] = inner[perm[i - 1]] * self.block[perm[i - 1]];
        }
        let mut blk_orig = alloc::vec![0i64; n];
        for i in 0..n - 1 {
            let m = self.strides[perm[i + 1]] / self.strides[perm[i]];
            blk_orig[perm[i]] = m / self.block[perm[i]];
        }
        let mut outer = alloc::vec![0i64; n];
        outer[perm[0]] = self.block.iter().product();
        for i in 0..n - 1 {
            outer[perm[i + 1]] = outer[perm[i]] * blk_orig[perm[i]];
        }
        outer.into_iter().chain(inner).collect()
    }

    fn index(b: &mut Build<'_, '_>, k: i64, at: At) -> ValueId {
        let ctx = &b.ssa.ctx().clone();
        b.value(&arith::Constant { value: ctx.integer(i128::from(k), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, at)
    }

    fn value(b: &mut Build<'_, '_>, x: &Ofr, at: At) -> ValueId {
        match *x {
            Ofr::Value(v) => v,
            Ofr::Const(k) => Self::index(b, k, at),
        }
    }

    /// 线性偏移（index）
    fn linear(&self, b: &mut Build<'_, '_>, offsets: &[Ofr], at: At) -> ValueId {
        let mut strides = self.blocked_strides();
        let offs: Vec<ValueId> = if self.block == self.shape {
            strides.drain(..self.shape.len());
            offsets.iter().map(|x| Self::value(b, x, at)).collect()
        } else {
            let mut divs = Vec::new();
            let mut rems = Vec::new();
            for (x, &blk) in offsets.iter().zip(&self.block) {
                let v = Self::value(b, x, at);
                let k = Self::index(b, blk, at);
                divs.push(b.value(&arith::DivSI { lhs: v, rhs: k, result: Ty::INDEX, ..Default::default() }, at));
                let v = Self::value(b, x, at);
                let k = Self::index(b, blk, at);
                rems.push(b.value(&arith::RemSI { lhs: v, rhs: k, result: Ty::INDEX, ..Default::default() }, at));
            }
            divs.into_iter().chain(rems).collect()
        };
        let mut lin = Self::index(b, 0, at);
        for (v, s) in offs.into_iter().zip(strides) {
            let k = Self::index(b, s, at);
            let m = b.value(&arith::MulI { lhs: v, rhs: k, result: Ty::INDEX, ..Default::default() }, at);
            lin = b.value(&arith::AddI { lhs: m, rhs: lin, result: Ty::INDEX, ..Default::default() }, at);
        }
        lin
    }
}
