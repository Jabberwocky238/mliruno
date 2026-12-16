//! create_mem_desc 与 load_matrix / store_matrix（上游 `CreateMemDescOpPattern`、`LoadStoreMatrixToXeVMPattern`）：
//! 共享内存基址（i32）加按 `mem_layout` 算出的线性偏移（同上游 `MemDescType::getLinearOffsets`）

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::{arith, llvm, xegpu, xevm};

use super::super::Build;
use super::{Conv, Ofr, bits, mixed, vec_of};
use crate::passes::dialects::xegpu_chip;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId) -> bool {
    if let Some(r) = b.ssa.op(o).get::<xegpu::CreateMemDescOp>() {
        let v = c.operand(b, r.source);
        c.map.insert(b.ssa.op(o).result(0), v);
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
    let Some(layout) = MemDesc::of(&b.ty(desc)) else { return false };
    let base = c.operand(b, desc);
    let data = data.map(|d| c.operand(b, d));
    let data_ty = match (&res, data) {
        (Some(t), _) => if t.shape().is_some() { vec_of(super::lanes(t), t.element_type().clone()) } else { t.clone() },
        (None, Some(d)) => b.ty(d),
        _ => return false,
    };
    let elem = if data_ty.shape().is_some() { data_ty.element_type().clone() } else { data_ty.clone() };
    let eb = bits(&elem);
    if eb % 8 != 0 {
        return false;
    }
    let at = At::Before(o);
    let lin = layout.linear(b, &offsets, at);
    let lin = b.value(&arith::IndexCastUI { input: lin, out: Type::int(32), ..Default::default() }, at);
    let size = b.value(&arith::Constant { value: Attribute::of_int((eb / 8).into(), Type::int(32)), result: Type::int(32), ..Default::default() }, at);
    let off = b.value(&arith::MulI { lhs: lin, rhs: size, result: Type::int(32), ..Default::default() }, at);
    let addr = b.value(&arith::AddI { lhs: base, rhs: off, result: Type::int(32), ..Default::default() }, at);
    let ptr = b.value(&llvm::IntToPtrOp { arg: addr, res: mlirformat::Cursor::fixed_type("!llvm.ptr<3>"), ..Default::default() }, at);
    if block_io {
        let n = data_ty.shape().map_or(1, |_| super::lanes(&data_ty));
        let int_ty = vec_of(n, Type::int(eb as u32));
        let vec_ty = if data_ty.shape().is_some() { data_ty.clone() } else { vec_of(1, data_ty.clone()) };
        match data {
            None => {
                let mut v = b.value(&xevm::BlockLoadOp { ptr, res: b.ssa.interners().legacy_ty(&int_ty), ..Default::default() }, at);
                if int_ty != vec_ty {
                    v = b.value(&mlirformat::dialects::vector::BitCastOp { source: v, result: vec_ty, ..Default::default() }, at);
                }
                Conv::replace(b, o, v);
            }
            Some(d) => {
                let d = if vec_ty != int_ty { b.value(&mlirformat::dialects::vector::BitCastOp { source: d, result: int_ty, ..Default::default() }, at) } else { d };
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
            let lt = c.convert(&t).unwrap_or(t);
            let v = b.value(&llvm::LoadOp { addr: ptr, res: lt, ..Default::default() }, at);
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
struct MemDesc {
    shape: Vec<i64>,
    strides: Vec<i64>,
    block: Vec<i64>,
}

/// `key = [a, b]` 里的整数
fn list(s: &str, key: &str) -> Option<Vec<i64>> {
    let r = s.split_once(key)?.1.trim_start().strip_prefix('=')?.trim_start().strip_prefix('[')?;
    Some(r.split(']').next()?.split(',').filter_map(|x| x.trim().parse().ok()).collect())
}

impl MemDesc {
    fn of(t: &Type<'_>) -> Option<Self> {
        let s = t.to_string();
        let body = s.strip_prefix("!xegpu.mem_desc<")?;
        let shape_txt = body.split([',', '>']).next()?;
        let v = mlirformat::Cursor::fixed_type(&alloc::format!("vector<{}>", shape_txt.trim()));
        let shape = v.dims()?;
        let strides = list(body, "stride").unwrap_or_else(|| shape[1..].iter().copied().chain([1]).collect());
        let block = list(body, "block").unwrap_or_else(|| shape.clone());
        Some(Self { shape, strides, block })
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
        b.value(&arith::Constant { value: Attribute::index(k), result: Type::Index, ..Default::default() }, at)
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
                divs.push(b.value(&arith::DivSI { lhs: v, rhs: k, result: Type::Index, ..Default::default() }, at));
                let v = Self::value(b, x, at);
                let k = Self::index(b, blk, at);
                rems.push(b.value(&arith::RemSI { lhs: v, rhs: k, result: Type::Index, ..Default::default() }, at));
            }
            divs.into_iter().chain(rems).collect()
        };
        let mut lin = Self::index(b, 0, at);
        for (v, s) in offs.into_iter().zip(strides) {
            let k = Self::index(b, s, at);
            let m = b.value(&arith::MulI { lhs: v, rhs: k, result: Type::Index, ..Default::default() }, at);
            lin = b.value(&arith::AddI { lhs: m, rhs: lin, result: Type::Index, ..Default::default() }, at);
        }
        lin
    }
}
