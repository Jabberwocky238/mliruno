//! create_mem_desc 与 load_matrix / store_matrix（上游 `CreateMemDescOpPattern`、`LoadStoreMatrixToXeVMPattern`）：
//! 共享内存基址（i32）加按 `mem_layout` 算出的线性偏移（同上游 `MemDescType::getLinearOffsets`）

use mlirformat::Shaped;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, ValueId, TypeTrait, Context};
use mlircontext::At;
use mlirformat::dialects::{arith, llvm, xegpu, xevm};

use super::{Conv, Ofr, bits, mixed};
use crate::passes::dialects::xegpu_chip;
use crate::PassRewriter;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId) -> bool {
    let ctx = rw.ctx();
    if let Some(r) = rw.ssa().op(o).get::<xegpu::CreateMemDescOp>() {
        let v = c.operand(rw, r.source);
        c.map.insert(rw.ssa().op(o).results()[0], v);
        c.dead.push(o);
        return true;
    }
    let (desc, offsets, data, res, block_io) = if let Some(r) = rw.ssa().op(o).get::<xegpu::LoadMatrixOp>() {
        (r.mem_desc, mixed(ctx, Some(r.const_offsets), &r.offsets), None, Some(r.res), r.subgroup_block_io)
    } else if let Some(r) = rw.ssa().op(o).get::<xegpu::StoreMatrixOp>() {
        (r.mem_desc, mixed(ctx, Some(r.const_offsets), &r.offsets), Some(r.data), None, r.subgroup_block_io)
    } else {
        return false;
    };
    if offsets.is_empty() {
        return false;
    }
    let Some(layout) = MemStrides::of(ctx, rw.ty_of(desc)) else { return false };
    let base = c.operand(rw, desc);
    let data = data.map(|d| c.operand(rw, d));
    let data_ty = match (&res, data) {
        (Some(t), _) => if Shaped::of(*t, ctx).and_then(|s| s.shape).is_some() { ctx.vector(&[super::lanes(ctx, *t)], ctx.elem(*t)) } else { *t },
        (None, Some(d)) => rw.ty_of(d),
        _ => return false,
    };
    let elem = if Shaped::of(data_ty, ctx).and_then(|s| s.shape).is_some() { ctx.elem(data_ty) } else { data_ty };
    let eb = bits(ctx, elem);
    if eb % 8 != 0 {
        return false;
    }
    let at = At::Before(o);
    let lin = layout.linear(rw, &offsets, at);
    let lin = rw.new_value(&arith::IndexCastUI { input: lin, out: Ty::I32, ..Default::default() }, at);
    let size = rw.int_const(ctx, 32, eb / 8, at);
    let off = rw.new_value(&arith::MulI { lhs: lin, rhs: size, result: Ty::I32, ..Default::default() }, at);
    let addr = rw.new_value(&arith::AddI { lhs: base, rhs: off, result: Ty::I32, ..Default::default() }, at);
    let ptr = rw.new_value(&llvm::IntToPtrOp { arg: addr, res: mlirformat::Cursor::fixed_type(ctx, "!llvm.ptr<3>"), ..Default::default() }, at);
    if block_io {
        let n = Shaped::of(data_ty, ctx).and_then(|s| s.shape).map_or(1, |_| super::lanes(ctx, data_ty));
        let int_ty = ctx.vector(&[n], ctx.int(eb as u32));
        let vec_ty = if Shaped::of(data_ty, ctx).and_then(|s| s.shape).is_some() { data_ty } else { ctx.vector(&[1], data_ty) };
        match data {
            None => {
                let mut v = rw.new_value(&xevm::BlockLoadOp { ptr, res: int_ty, ..Default::default() }, at);
                if int_ty != vec_ty {
                    v = rw.new_value(&mlirformat::dialects::vector::BitCastOp { source: v, result: vec_ty, ..Default::default() }, at);
                }
                Conv::replace(rw, o, v);
            }
            Some(d) => {
                let d = if vec_ty != int_ty { rw.new_value(&mlirformat::dialects::vector::BitCastOp { source: d, result: int_ty, ..Default::default() }, at) } else { d };
                rw.create_at(&xevm::BlockStoreOp { ptr, val: d, ..Default::default() }, at);
                rw.erase(o);
            }
        }
        return true;
    }
    if !matches!(xegpu_chip(rw.ssa(), o).as_deref(), Some("pvc" | "bmg" | "cri")) {
        return false;
    }
    match (data, res) {
        (None, Some(t)) => {
            let lt = c.convert(ctx, t).unwrap_or(t);
            let v = rw.new_value(&llvm::LoadOp { addr: ptr, res: lt, ..Default::default() }, at);
            Conv::replace(rw, o, v);
        }
        (Some(d), _) => {
            rw.create_at(&llvm::StoreOp { value: d, addr: ptr, ..Default::default() }, at);
            rw.erase(o);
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

    fn index(rw: &mut PassRewriter<'_, '_>, k: i64, at: At) -> ValueId {
        let ctx = rw.ctx();
        rw.index_const(ctx, k, at)
    }

    fn value(rw: &mut PassRewriter<'_, '_>, x: &Ofr, at: At) -> ValueId {
        match *x {
            Ofr::V(v) => v,
            Ofr::C(k) => Self::index(rw, k, at),
        }
    }

    /// 线性偏移（index）
    fn linear(&self, rw: &mut PassRewriter<'_, '_>, offsets: &[Ofr], at: At) -> ValueId {
        let mut strides = self.blocked_strides();
        let offs: Vec<ValueId> = if self.block == self.shape {
            strides.drain(..self.shape.len());
            offsets.iter().map(|x| Self::value(rw, x, at)).collect()
        } else {
            let mut divs = Vec::new();
            let mut rems = Vec::new();
            for (x, &blk) in offsets.iter().zip(&self.block) {
                let v = Self::value(rw, x, at);
                let k = Self::index(rw, blk, at);
                divs.push(rw.new_value(&arith::DivSI { lhs: v, rhs: k, result: Ty::INDEX, ..Default::default() }, at));
                let v = Self::value(rw, x, at);
                let k = Self::index(rw, blk, at);
                rems.push(rw.new_value(&arith::RemSI { lhs: v, rhs: k, result: Ty::INDEX, ..Default::default() }, at));
            }
            divs.into_iter().chain(rems).collect()
        };
        let mut lin = Self::index(rw, 0, at);
        for (v, s) in offs.into_iter().zip(strides) {
            let k = Self::index(rw, s, at);
            let m = rw.new_value(&arith::MulI { lhs: v, rhs: k, result: Ty::INDEX, ..Default::default() }, at);
            lin = rw.new_value(&arith::AddI { lhs: m, rhs: lin, result: Ty::INDEX, ..Default::default() }, at);
        }
        lin
    }
}
