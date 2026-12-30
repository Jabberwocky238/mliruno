//! 缓冲区访存：`amdgpu.fat_raw_buffer_cast` 与 `raw_buffer_{load,store,atomic_*}`

use mlirformat::dialects::llvm::IntegerOverflowFlags;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{amdgpu, llvm, rocdl};
use mlirformat::{Shaped, Printer};

use super::{I32, bitcast, int, make};
use crate::passes::conversions::llvm_const::LlvmConst;
use crate::passes::conversions::memref_to_llvm::Layout;
use crate::passes::conversions::vector_to_llvm::gep;
use crate::passes::conversions::{Cast, LlvmTypes, positions};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(FatRawBufferCast(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferLoadOp>::new(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferStoreOp>::new(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferAtomicFaddOp>::new(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferAtomicFmaxOp>::new(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferAtomicSmaxOp>::new(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferAtomicUminOp>::new(types, chipset))
        .add(RawBuffer::<amdgpu::RawBufferAtomicCmpswapOp>::new(types, chipset));
}

const GFX942: Chipset = Chipset::new(9, 4, 2);
const GFX1250: Chipset = Chipset::new(12, 5, 0);
const I64: Ty = Ty::I64;

/// `boundsCheck` 缺省为真
fn bounds_check(ctx: &Context, a: &Option<Attr>) -> bool {
    !matches!(a.map(|x| ctx.attr_data(x)), Some(AttrData::Bool(false)))
}

fn extract(rw: &mut Rewriter<'_, '_>, op: OpId, d: ValueId, pos: &[i64], res: Ty) -> ValueId {
    let ctx = rw.ctx();
    let h_res = res;
    make(rw, op, &llvm::ExtractValueOp { container: d, position: positions(ctx, pos), res: h_res, ..Default::default() })
}

fn mul(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, res: Ty) -> ValueId {
    let h_res = res;
    make(rw, op, &llvm::MulOp { lhs: a, rhs: b, overflow_flags: IntegerOverflowFlags::none, res: h_res, ..Default::default() })
}

fn add(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, res: Ty) -> ValueId {
    let h_res = res;
    make(rw, op, &llvm::AddOp { lhs: a, rhs: b, overflow_flags: IntegerOverflowFlags::none, res: h_res, ..Default::default() })
}

/// 元素字节数（`index` 按转换后的位宽）
fn elem_bytes(ctx: &Context, t: &LlvmTypes, lay: &Layout) -> i64 {
    let bits = match &lay.elem {
        &Ty::INDEX => t.index_bits(),
        e => bits_of(ctx, *e).unwrap_or(0),
    };
    i64::from(bits / 8)
}

/// 标量 / 向量的位宽
fn bits_of(ctx: &Context, t: Ty) -> Option<u32> {
    Some(ctx.bit_width(ctx.elem(t))? * u32::try_from(ctx.element_count(t)?).ok()?)
}

/// 首元素地址（MLIR `MemRefDescriptor::bufferPtr`）：对齐指针，偏移非 0 时再 `gep 偏移`
fn buffer_ptr(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lay: &Layout, d: ValueId, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let ptr = extract(rw, op, d, &[1], lay.ptr.clone());
    if lay.offset == Some(0) {
        return ptr;
    }
    let off = match lay.offset {
        Some(o) => LlvmConst::new(rw, op).index(ctx, t, o),
        None => extract(rw, op, d, &[2], t.index(ctx)),
    };
    gep(rw, ptr, off, lay.elem, lay.ptr, 0, op)
}

/// 缓冲区记录数：最大合法下标后一个元素的字节偏移（MLIR `getNumRecords`）
fn num_records(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lay: &Layout, d: ValueId, bytes: i64, c: Chipset, bc: bool, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    if c >= GFX1250 && !bc {
        return LlvmConst::new(rw, op).int(ctx, I64, (1i64 << 45) - 1);
    }
    let rank = lay.sizes.len();
    if lay.sizes.iter().chain(&lay.strides).all(Option::is_some) {
        let mut size = i64::from(rank == 0);
        for (n, s) in lay.sizes.iter().zip(&lay.strides) {
            size = size.max(n.unwrap_or(0) * s.unwrap_or(0));
        }
        return LlvmConst::new(rw, op).int(ctx, I64, size * bytes);
    }
    let mut max: Option<ValueId> = None;
    for i in 0..rank {
        let n = extract(rw, op, d, &[3, i as i64], t.index(ctx));
        let s = extract(rw, op, d, &[4, i as i64], t.index(ctx));
        let m = mul(rw, op, n, s, t.index(ctx));
        max = Some(match max {
            Some(a) => {
                let h_res = t.index(ctx);
                make(rw, op, &llvm::UMaxOp { a, b: m, res: h_res, ..Default::default() })
            }
            None => m,
        });
    }
    let mut max = max.unwrap_or_else(|| LlvmConst::new(rw, op).int(ctx, I64, 0));
    max = unsigned_to(rw, op, max, 64);
    let b = LlvmConst::new(rw, op).int(ctx, I64, bytes);
    mul(rw, op, max, b, I64)
}

/// 无符号整数截断 / 零扩展到 `w` 位（MLIR `convertUnsignedToI32` / `I64`）
fn unsigned_to(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, w: u32) -> ValueId {
    let ctx = rw.ctx();
    let vw = ctx.bit_width(rw.ty_of(v)).unwrap_or(w);
    if vw == w {
        v
    } else if vw > w {
        let h_res = int(ctx, w);
        make(rw, op, &llvm::TruncOp { arg: v, res: h_res, ..Default::default() })
    } else {
        let h_res = int(ctx, w);
        make(rw, op, &llvm::ZExtOp { arg: v, res: h_res, ..Default::default() })
    }
}

/// 缓冲区资源描述符（MLIR `makeBufferRsrc`）
fn make_rsrc(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, base: ValueId, records: ValueId, bc: bool, c: Chipset, swizzle: Option<ValueId>, space: u32, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let i16 = int(ctx, 16);
    let stride = match swizzle {
        // MI-300 起：stride 字段第 14 位开 cache swizzle
        Some(s) if c.major == 9 && c >= GFX942 => {
            let h_res = i16;
            let z = make(rw, op, &llvm::ZExtOp { arg: s, res: h_res, ..Default::default() });
            let bit = LlvmConst::new(rw, op).int(ctx, i16, 1 << 14);
            let h_res = i16;
            make(rw, op, &llvm::OrOp { lhs: z, rhs: bit, is_disjoint: true, res: h_res, ..Default::default() })
        }
        _ => LlvmConst::new(rw, op).int(ctx, i16, 0),
    };
    let mut flags: i64 = 0;
    if c < GFX1250 {
        // 数据格式（忽略但须非零）：7 = float、4 = 32 位
        flags |= (7 << 12) | (4 << 15);
        if c.major >= 10 {
            flags |= 1 << 24;
            flags |= (if bc { 3 } else { 2 }) << 28;
        }
    }
    let flags = LlvmConst::new(rw, op).int(ctx, I32, i64::from(flags as i32));
    make(rw, op, &rocdl::MakeBufferRsrcOp { base, stride, num_records: records, flags, res: t.ptr_in(ctx, space), ..Default::default() })
}

/// `amdgpu.fat_raw_buffer_cast` → `rocdl.make.buffer.rsrc`（地址空间 7）装回 memref 描述符
struct FatRawBufferCast(LlvmTypes, Chipset);

impl<'a> Rule<'a> for FatRawBufferCast {
    type Root = amdgpu::FatRawBufferCastOp;

    fn rewrite(&self, r: &amdgpu::FatRawBufferCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let mty = rw.ty_of(r.source);
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let Some(res_ty) = t.memref_descriptor(ctx, r.result) else { return false };
        let d = Cast::operand(rw, t, r.source, op);
        let bc = bounds_check(ctx, &r.bounds_check);
        let records = match r.valid_bytes {
            Some(v) => Cast::operand(rw, t, v, op),
            None => {
                let bytes = elem_bytes(ctx, t, &lay);
                num_records(rw, t, &lay, d, bytes, self.1, bc, op)
            }
        };
        let base = if r.reset_offset { buffer_ptr(rw, t, &lay, d, op) } else { extract(rw, op, d, &[1], lay.ptr.clone()) };
        let offset = if r.reset_offset { LlvmConst::new(rw, op).index(ctx, t, 0) } else { extract(rw, op, d, &[2], t.index(ctx)) };
        let rank = lay.sizes.len();
        let arr = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.array<{rank} x {}>", Printer::type_text(ctx, t.index(ctx))));
        let shape = (rank > 0).then(|| (extract(rw, op, d, &[3], arr.clone()), extract(rw, op, d, &[4], arr)));
        let swizzle = r.cache_swizzle_stride.map(|s| Cast::operand(rw, t, s, op));
        let fat = make_rsrc(rw, t, base, records, bc, self.1, swizzle, 7, op);
        let mut v = make(rw, op, &llvm::PoisonOp { res: res_ty, ..Default::default() });
        let set = |rw: &mut Rewriter<'_, '_>, v: ValueId, x: ValueId, p: i64| {
            let h_res = res_ty;
            make(rw, op, &llvm::InsertValueOp { container: v, value: x, position: positions(ctx, &[p]), res: h_res, ..Default::default() })
        };
        v = set(rw, v, fat, 0);
        v = set(rw, v, fat, 1);
        v = set(rw, v, offset, 2);
        if let Some((sizes, strides)) = shape {
            v = set(rw, v, sizes, 3);
            v = set(rw, v, strides, 4);
        }
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 一种 `amdgpu.raw_buffer_*` 的各部分
struct Parts {
    memref: ValueId,
    indices: Vec<ValueId>,
    bounds_check: bool,
    index_offset: i64,
    sgpr_offset: Option<ValueId>,
    /// 写入的数据（store、原子操作）
    store: Option<ValueId>,
    /// cmpswap 的比较值
    cmp: Option<ValueId>,
    /// 结果类型（load、原子操作的旧值）
    result: Option<Ty>,
}

/// 对应的 `rocdl.raw.ptr.buffer.*`
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Load,
    Store,
    Fadd,
    Fmax,
    Smax,
    Umin,
    Cmpswap,
}

/// 每种 raw buffer op 拆成 [`Parts`]
trait RawBufferOp {
    const KIND: Kind;
    fn parts(&self, ctx: &Context) -> Parts;
}

fn index_offset(ctx: &Context, a: &Option<Attr>) -> i64 {
    a.as_ref().map_or(0, |a| ctx.attr_data(*a).as_i64().unwrap_or(0))
}

impl RawBufferOp for amdgpu::RawBufferLoadOp {
    const KIND: Kind = Kind::Load;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: None, cmp: None, result: Some(self.value) }
    }
}

impl RawBufferOp for amdgpu::RawBufferStoreOp {
    const KIND: Kind = Kind::Store;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: Some(self.value), cmp: None, result: None }
    }
}

impl RawBufferOp for amdgpu::RawBufferAtomicFaddOp {
    const KIND: Kind = Kind::Fadd;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: Some(self.value), cmp: None, result: Some(self.old_value) }
    }
}

impl RawBufferOp for amdgpu::RawBufferAtomicFmaxOp {
    const KIND: Kind = Kind::Fmax;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: Some(self.value), cmp: None, result: Some(self.old_value) }
    }
}

impl RawBufferOp for amdgpu::RawBufferAtomicSmaxOp {
    const KIND: Kind = Kind::Smax;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: Some(self.value), cmp: None, result: Some(self.old_value) }
    }
}

impl RawBufferOp for amdgpu::RawBufferAtomicUminOp {
    const KIND: Kind = Kind::Umin;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: Some(self.value), cmp: None, result: Some(self.old_value) }
    }
}

impl RawBufferOp for amdgpu::RawBufferAtomicCmpswapOp {
    const KIND: Kind = Kind::Cmpswap;
    fn parts(&self, ctx: &Context) -> Parts {
        Parts { memref: self.memref, indices: self.indices.clone(), bounds_check: bounds_check(ctx, &self.bounds_check), index_offset: index_offset(ctx, &self.index_offset), sgpr_offset: self.sgpr_offset, store: Some(self.src), cmp: Some(self.cmp), result: Some(self.value.clone()) }
    }
}

/// `amdgpu.raw_buffer_*` → `rocdl.make.buffer.rsrc`（地址空间 8）+ `rocdl.raw.ptr.buffer.*`（MLIR `RawBufferOpLowering`）
struct RawBuffer<T>(LlvmTypes, Chipset, core::marker::PhantomData<fn() -> T>);

impl<T> RawBuffer<T> {
    fn new(types: LlvmTypes, chipset: Chipset) -> Self {
        Self(types, chipset, core::marker::PhantomData)
    }
}

/// 一次读写最多 128 位
const MAX_VECTOR_BITS: u32 = 128;

impl<'a, T> Rule<'a> for RawBuffer<T>
where
    T: RawBufferOp + mlircontext::Op + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (t, c) = (&self.0, self.1);
        if c.major < 9 {
            return false;
        }
        let p = r.parts(ctx);
        let wanted = match (p.store, &p.result) {
            (Some(s), _) => rw.ty_of(s),
            (None, Some(r)) => *r,
            (None, None) => return false,
        };
        let llvm_wanted = t.convert(ctx, wanted);
        let mty = rw.ty_of(p.memref);
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let bytes = elem_bytes(ctx, t, &lay);
        let byte_width = LlvmConst::new(rw, op).int(ctx, I32, bytes);

        // 总宽 ≤ 32 位的向量按标量整数读写；元素不到 32 位而总宽更大的按 i32 向量；cmpswap 的浮点换成整数
        let mut val_ty = llvm_wanted.clone();
        if p.cmp.is_some()
            && let TypeData::Float(_) = ctx.ty_data(wanted)
        {
            val_ty = int(ctx, ctx.bit_width(wanted).unwrap_or(32));
        }
        if Shaped::of(wanted, ctx).is_some() {
            let n = ctx.element_count(wanted).unwrap_or(0) as u32;
            let eb = ctx.bit_width(ctx.elem(wanted)).unwrap_or(0);
            let total = eb * n;
            let packed_f16 = T::KIND == Kind::Fadd && n == 2;
            if total > MAX_VECTOR_BITS {
                return false;
            }
            if !packed_f16 && eb < 32 {
                if total > 32 {
                    if total % 32 != 0 {
                        return false;
                    }
                    val_ty = ctx.vector(&[i64::from(total / 32)], I32);
                } else {
                    val_ty = int(ctx, total);
                }
            }
        }
        if Shaped::of(val_ty, ctx).is_some() && ctx.element_count(val_ty) == Some(1) {
            val_ty = ctx.elem(val_ty).clone();
        }

        let mut args = Vec::with_capacity(6);
        for v in [p.store, p.cmp].into_iter().flatten() {
            let v = Cast::operand(rw, t, v, op);
            args.push(if val_ty != llvm_wanted { bitcast(rw, op, v, val_ty.clone()) } else { v });
        }

        let d = Cast::operand(rw, t, p.memref, op);
        let ptr = buffer_ptr(rw, t, &lay, d, op);
        let records = num_records(rw, t, &lay, d, bytes, c, p.bounds_check, op);
        let rsrc = make_rsrc(rw, t, ptr, records, p.bounds_check, c, None, 8, op);

        // 线性下标（i32），步长为 1 的维不乘
        let mut index: Option<ValueId> = None;
        for (i, &x) in p.indices.iter().enumerate() {
            let mut inc = Cast::operand(rw, t, x, op);
            let stride = lay.strides.get(i).copied().flatten();
            if stride != Some(1) {
                let s = match stride {
                    Some(n) => LlvmConst::new(rw, op).int(ctx, I32, n),
                    None => {
                        let s = extract(rw, op, d, &[4, i as i64], t.index(ctx));
                        unsigned_to(rw, op, s, 32)
                    }
                };
                inc = mul(rw, op, inc, s, I32);
            }
            index = Some(match index {
                Some(a) => add(rw, op, a, inc, I32),
                None => inc,
            });
        }
        let mut voffset = match index {
            Some(v) => v,
            None => LlvmConst::new(rw, op).int(ctx, I32, 0),
        };
        if p.index_offset > 0 {
            let k = LlvmConst::new(rw, op).int(ctx, I32, p.index_offset);
            voffset = add(rw, op, voffset, k, I32);
        }
        let voffset = mul(rw, op, voffset, byte_width, I32);
        let sgpr = match p.sgpr_offset {
            Some(s) => Cast::operand(rw, t, s, op),
            None => LlvmConst::new(rw, op).int(ctx, I32, 0),
        };
        let soffset = mul(rw, op, sgpr, byte_width, I32);

        let (offset, res) = (voffset, val_ty.clone());
        let v = match T::KIND {
            Kind::Load => Some(make(rw, op, &rocdl::RawPtrBufferLoadOp { rsrc, offset, soffset, res: res, ..Default::default() })),
            Kind::Store => {
                rw.create(&rocdl::RawPtrBufferStoreOp { vdata: args[0], rsrc, offset, soffset, ..Default::default() }, op);
                None
            }
            Kind::Fadd => Some(make(rw, op, &rocdl::RawPtrBufferAtomicFaddOp { vdata: args[0], rsrc, offset, soffset, res: res, ..Default::default() })),
            Kind::Fmax => Some(make(rw, op, &rocdl::RawPtrBufferAtomicFmaxOp { vdata: args[0], rsrc, offset, soffset, res: res, ..Default::default() })),
            Kind::Smax => Some(make(rw, op, &rocdl::RawPtrBufferAtomicSmaxOp { vdata: args[0], rsrc, offset, soffset, res: res, ..Default::default() })),
            Kind::Umin => Some(make(rw, op, &rocdl::RawPtrBufferAtomicUminOp { vdata: args[0], rsrc, offset, soffset, res: res, ..Default::default() })),
            Kind::Cmpswap => Some(make(rw, op, &rocdl::RawPtrBufferAtomicCmpSwapOp { src: args[0], cmp: args[1], rsrc, offset, soffset, res: res, ..Default::default() })),
        };
        match v {
            Some(v) => {
                let v = if val_ty != llvm_wanted { bitcast(rw, op, v, llvm_wanted) } else { v };
                Cast::replace(rw, op, &[v]);
            }
            None => Cast::replace(rw, op, &[]),
        }
        true
    }
}
