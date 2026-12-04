use alloc::format;
use crate::{LlvmAttrs, LlvmTarget};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::nvgpu;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, Shaped, ShapedKind, Signedness, Type};

use super::types::{NvgpuType, Swizzle};
use crate::patterns;
use crate::{ConversionRewriter, LlvmOptions, MemrefToLlvm, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{arith, llvm, memref, nvvm};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const EXCLUDE_4LSB: u32 = 4;

const WARP_SIZE: i64 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MmaType {
    F16,
    Bf16,
    F32,
    Tf32,
    F64,
    S8,
    S4,
    S32,
}

impl MmaType {
    const fn name(self) -> &'static str {
        match self {
            MmaType::F16 => "f16",
            MmaType::Bf16 => "bf16",
            MmaType::F32 => "f32",
            MmaType::Tf32 => "tf32",
            MmaType::F64 => "f64",
            MmaType::S8 => "s8",
            MmaType::S4 => "s4",
            MmaType::S32 => "s32",
        }
    }

    fn multiplicand(t: &Type<'_>) -> Option<Self> {
        Some(match t.element_type() {
            Type::Integer { width: 8, .. } => MmaType::S8,
            Type::Integer { width: 4, .. } => MmaType::S4,
            Type::Float(FloatKind::F16) => MmaType::F16,
            Type::Float(FloatKind::BF16) => MmaType::Bf16,
            Type::Float(FloatKind::F64) => MmaType::F64,
            Type::Float(FloatKind::F32) => MmaType::Tf32,
            _ => return None,
        })
    }

    fn accumulator(t: &Type<'_>) -> Option<Self> {
        Some(match t.element_type() {
            Type::Float(FloatKind::F16) => MmaType::F16,
            Type::Float(FloatKind::F32) => MmaType::F32,
            Type::Float(FloatKind::F64) => MmaType::F64,
            Type::Integer { width: 32, .. } => MmaType::S32,
            Type::Shaped(s) if s.kind == ShapedKind::Vector && matches!(*s.elem, Type::Float(FloatKind::F16)) => MmaType::F16,
            _ => return None,
        })
    }
}

impl From<MmaType> for Attribute<'static> {
    fn from(t: MmaType) -> Self {
        Attribute::dialect_with("nvvm.mma_type", t.name())
    }
}

fn wgmma_type(t: &Type<'_>, result: bool) -> Option<&'static str> {
    Some(match t {
        Type::Float(FloatKind::F32 | FloatKind::TF32) => {
            if result {
                "f32"
            } else {
                "tf32"
            }
        }
        Type::Float(FloatKind::F16) => "f16",
        Type::Float(FloatKind::BF16) => "bf16",
        Type::Float(FloatKind::F8E4M3FN) => "e4m3",
        Type::Float(FloatKind::F8E5M2) => "e5m2",
        Type::Integer { width: 1, .. } => "b1",
        Type::Integer { width: 8, signedness: Signedness::Unsigned } => "u8",
        Type::Integer { width: 8, .. } => "s8",
        Type::Integer { width: 32, .. } => "s32",
        _ => return None,
    })
}

fn tensor_map_data_type(t: &Type<'_>) -> Option<i64> {
    Some(match t {
        Type::Integer { width: 8, signedness: Signedness::Unsigned } => 0,
        Type::Integer { width: 16, signedness: Signedness::Unsigned } => 1,
        Type::Integer { width: 32, signedness: Signedness::Unsigned } => 2,
        Type::Integer { width: 64, signedness: Signedness::Unsigned } => 4,
        Type::Integer { width: 32, signedness: Signedness::Signless } => 3,
        Type::Integer { width: 64, signedness: Signedness::Signless } => 5,
        Type::Float(FloatKind::F16) => 6,
        Type::Float(FloatKind::F32) => 7,
        Type::Float(FloatKind::F64) => 8,
        Type::Float(FloatKind::BF16) => 9,
        _ => return None,
    })
}

pub struct NvgpuToNvvm;

#[patterns(converter, options = LlvmOptions)]
impl NvgpuToNvvm {
    fn ty<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn nv(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<NvgpuType<'static>> {
        NvgpuType::parse(&cr.rw.body[v].ty, cr.rw.body.ctx.opt)
    }

    fn int(a: &Attribute<'_>) -> Option<i64> {
        match a {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }

    pub(super) fn c<'a>(cr: &mut Cr<'_, 'a, '_>, v: i64, w: u32) -> ValueId {
        cr.llvm_constant(Attribute::of_int(v.into(), Type::int(w)), Type::int(w))
    }

    fn c64(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.llvm_constant(Attribute::i32(v), Type::int(64))
    }

    /// `to` of `a`, of type `t`
    fn op1<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, t: Type<'a>) -> ValueId {
        let op = to.make(&cr.rw.body, &[a], t, &LlvmAttrs::default());
        cr.emit_box(op)
    }

    /// `to` of `a` and `b`, of `a`'s type
    fn op2<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, b: ValueId) -> ValueId {
        let t = Self::ty(cr, a);
        let op = to.make(&cr.rw.body, &[a, b], t, &LlvmAttrs::default());
        cr.emit_box(op)
    }

    /// [`op2`](Self::op2) with no overflow flags
    fn arith<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, b: ValueId) -> ValueId {
        let t = Self::ty(cr, a);
        let op = to.make(&cr.rw.body, &[a, b], t, &LlvmAttrs { overflow: Some(Attribute::i32(0)), ..LlvmAttrs::default() });
        cr.emit_box(op)
    }

    fn trunc32(cr: &mut Cr<'_, '_, '_>, v: ValueId) -> ValueId {
        match Self::ty(cr, v).int_width() {
            Some((w, _)) if w <= 32 => v,
            _ => cr.emit(llvm::TruncOp { arg: v, overflow_flags: Some(Attribute::i32(0)), arg_ty: cr.ty(v), res: Type::int(32), ..Default::default() }),
        }
    }

    fn memref<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Option<Shaped<'a>> {
        match &cr.rw.body[v].ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(*s.clone()),
            _ => None,
        }
    }

    fn element_ptr(cr: &mut Cr<'_, '_, '_>, o: LlvmOptions, orig: ValueId, desc: ValueId, indices: &[ValueId]) -> Option<ValueId> {
        let s = Self::memref(cr, orig)?;
        MemrefToLlvm::strided_ptr(cr, o, &s, desc, indices, 0)
    }

    fn mbarrier_ptr(cr: &mut Cr<'_, '_, '_>, o: LlvmOptions, orig: ValueId, desc: ValueId, id: ValueId) -> Option<ValueId> {
        let Some(NvgpuType::MbarrierGroup { shared, barriers }) = Self::nv(cr, orig) else { return None };
        let s = NvgpuType::mbarrier_memref(shared, barriers);
        MemrefToLlvm::strided_ptr(cr, o, &s, desc, &[id], 0)
    }

    fn groups<'v>(cr: &Cr<'_, '_, '_>, op: OpId, operands: &'v [Vec<ValueId>]) -> Vec<&'v [Vec<ValueId>]> {
        let sizes = crate::llvm::targets::operand_segments(cr.rw.body, op).unwrap_or_else(|| vec![1; operands.len()]);
        let mut rest = operands;
        sizes.into_iter().map(|n| {
            let (g, r) = rest.split_at(n.min(rest.len()));
            rest = r;
            g
        }).collect()
    }

    fn firsts(g: &[Vec<ValueId>]) -> Vec<ValueId> {
        g.iter().filter_map(|v| v.first().copied()).collect()
    }

    fn mem_scope(scope: &str) -> Attribute<'static> {
        Attribute::dialect_with("nvvm.mem_scope", scope)
    }

    fn unpack(cr: &mut Cr<'_, '_, '_>, v: ValueId, ptx: MmaType) -> Vec<ValueId> {
        let t = Self::ty(cr, v);
        let Ok(LlvmType::Array(n, elem)) = LlvmType::try_from(&t) else { return vec![v] };
        let elem: Type<'_> = (*elem).clone();
        let inner = match &elem {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Some((elem.element_count().unwrap_or(0), (*s.elem).clone())),
            _ => None,
        };
        let mut out = Vec::new();
        for i in 0..n as i64 {
            let x = cr.extract(v, &[i]);
            let to_i32 = match &inner {
                Some((4, Type::Integer { width: 8, .. })) | Some((8, Type::Integer { width: 4, .. })) => true,
                Some((1, Type::Float(FloatKind::F32))) => ptx == MmaType::Tf32,
                Some((2, Type::Float(FloatKind::BF16))) => ptx == MmaType::Bf16,
                _ => false,
            };
            if to_i32 {
                out.push(Self::op1(cr, crate::map_target!(mlirformat::llvm::BitcastOp), x, Type::int(32)));
                continue;
            }
            match &inner {
                Some((k, e @ (Type::Integer { width: 32, .. } | Type::Float(FloatKind::F64 | FloatKind::F32)))) => {
                    for idx in 0..*k as i64 {
                        let c = Self::c(cr, idx, 64);
                        out.push(cr.emit(llvm::ExtractElementOp { vector: x, position: c, vector_ty: cr.ty(x), position_ty: cr.ty(c), res: e.clone(), ..Default::default() }));
                    }
                }
                _ => out.push(x),
            }
        }
        out
    }

    fn intrinsic_result<'a>(t: &Type<'a>) -> Type<'a> {
        let Ok(LlvmType::Array(n, elem)) = LlvmType::try_from(t) else { return t.clone() };
        let n = n as usize;
        let v = |k: i64, e: Type<'static>| Type::vector(&[k], &[false], e);
        let f32t = Type::Float(FloatKind::F32);
        let f64t = Type::Float(FloatKind::F64);
        let e: Type<'a> = (*elem).clone();
        if e == v(2, Type::Float(FloatKind::F16)) {
            LlvmType::literal(vec![e; n])
        } else if e == v(2, Type::int(32)) {
            LlvmType::literal(vec![Type::int(32); n * 2])
        } else if e == v(2, f64t.clone()) {
            LlvmType::literal(vec![f64t.clone(), f64t])
        } else if e == v(2, f32t.clone()) {
            LlvmType::literal(vec![f32t; n * 2])
        } else if e == v(1, f32t.clone()) {
            LlvmType::literal(vec![f32t; n])
        } else {
            t.clone()
        }
    }

    fn intrinsic_to_fragment<'a>(cr: &mut Cr<'_, 'a, '_>, res_ty: &Type<'a>, r: ValueId) -> ValueId {
        let Ok(LlvmType::Array(_, elem)) = LlvmType::try_from(res_ty) else { return r };
        let elem: Type<'a> = (*elem).clone();
        let st = Self::ty(cr, r);
        let Ok(LlvmType::Struct { body: Some(body), .. }) = LlvmType::try_from(&st) else { return r };
        let members = body.len();
        let v = |k: i64, e: Type<'static>| Type::vector(&[k], &[false], e);
        let mut elements = Vec::new();
        if elem == v(2, Type::Float(FloatKind::F16)) || elem == v(1, Type::Float(FloatKind::F32)) {
            for i in 0..members as i64 {
                let x = cr.extract(r, &[i]);
                elements.push(if Self::ty(cr, x) == elem { x } else { Self::op1(cr, crate::map_target!(mlirformat::llvm::BitcastOp), x, elem.clone()) });
            }
        }
        if elem == v(2, Type::int(32)) || elem == v(2, Type::Float(FloatKind::F64)) || elem == v(2, Type::Float(FloatKind::F32)) {
            for i in 0..(members / 2) as i64 {
                let mut vec = cr.poison(elem.clone());
                let x1 = cr.extract(r, &[i * 2]);
                let x2 = cr.extract(r, &[i * 2 + 1]);
                let c0 = Self::c(cr, 0, 32);
                vec = cr.emit(llvm::InsertElementOp { vector: vec, value: x1, position: c0, value_ty: cr.ty(x1), position_ty: cr.ty(c0), res: elem.clone(), ..Default::default() });
                let c1 = Self::c(cr, 1, 32);
                vec = cr.emit(llvm::InsertElementOp { vector: vec, value: x2, position: c1, value_ty: cr.ty(x2), position_ty: cr.ty(c1), res: elem.clone(), ..Default::default() });
                elements.push(vec);
            }
        }
        let mut out = cr.poison(res_ty.clone());
        for (i, e) in elements.into_iter().enumerate() {
            out = cr.insert_value(out, e, &[i as i64]);
        }
        out
    }

    #[convert(nvgpu::LdMatrixOp)]
    fn ldmatrix<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, ld: nvgpu::LdMatrixOp<'a>) -> bool {
        let res = Self::ty(cr, cr.rw.body[op].results[0]);
        let (Some(dims), Some(final_ty)) = (res.dims(), cr.converted(&res)) else { return false };
        let inner = Type::vector(&[dims[1]], &[false], res.element_type().clone());
        let regs = dims[0];
        let ld_ty = if regs > 1 { LlvmType::literal(vec![Type::int(32); regs as usize]) } else { Type::int(32) };
        let Some(tiles) = Self::int(&ld.num_tiles) else { return false };
        let transpose = matches!(ld.transpose, Attribute::Unit | Attribute::Bool(true));
        let src = cr.rw.body[op].operands()[0];
        let indices: Vec<ValueId> = Self::firsts(&operands[1..]);
        cr.rw.set_before(op);
        let Some(ptr) = Self::element_ptr(cr, o, src, operands[0][0], &indices) else { return false };
        let ld = cr.emit(nvvm::LdMatrixOp {
            ptr,
            num: Attribute::i32(tiles),
            layout: Attribute::dialect("nvvm.mma_layout", if transpose { "<col>" } else { "<row>" }),
            shape: Attribute::dialect("nvvm.ld_st_matrix_shape", "<m = 8, n = 8>"),
            elt_type: Attribute::dialect("nvvm.ld_st_matrix_elt_type", "<b16>"),
            ptr_ty: cr.ty(ptr),
            res: ld_ty,
            ..Default::default()
        });
        let mut out = cr.poison(final_ty);
        for i in 0..regs {
            let reg = if regs > 1 { cr.extract(ld, &[i]) } else { ld };
            let cast = Self::op1(cr, crate::map_target!(mlirformat::llvm::BitcastOp), reg, inner.clone());
            out = cr.insert_value(out, cast, &[i]);
        }
        cr.replace(op, vec![vec![out]]);
        true
    }

    fn mma_shape(shape: &Attribute<'_>) -> Option<[i64; 3]> {
        shape.int_values()?.try_into().ok()
    }

    fn mma_types(cr: &Cr<'_, '_, '_>, op: OpId, b_from_a: bool, tf32: bool) -> Option<(MmaType, MmaType, MmaType, bool)> {
        let ops = &cr.rw.body[op].operands();
        let (a, b, c) = (Self::ty(cr, ops[0]), Self::ty(cr, ops[if b_from_a { 0 } else { 1 }]), Self::ty(cr, ops[2]));
        if matches!(a.element_type(), Type::Float(FloatKind::F32)) && !tf32 {
            return None;
        }
        Some((MmaType::multiplicand(&a)?, MmaType::multiplicand(&b)?, MmaType::accumulator(c.element_type())?, matches!(a.element_type(), Type::Integer { .. })))
    }

    #[convert(nvgpu::MmaSyncOp)]
    fn mma_sync<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, mma: nvgpu::MmaSyncOp<'a>) -> bool {
        let Some((pa, pb, pc, int)) = Self::mma_types(cr, op, true, mma.tf32_enabled) else { return false };
        let Some([m, n, k]) = Self::mma_shape(&mma.mma_shape) else { return false };
        let res = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(desired) = cr.converted(&res) else { return false };
        cr.rw.set_before(op);
        let a = Self::unpack(cr, operands[0][0], pa);
        let b = Self::unpack(cr, operands[1][0], pb);
        let c = Self::unpack(cr, operands[2][0], pc);
        let intrinsic = Self::intrinsic_result(&desired);
        let body = &*cr.rw.body;
        let mma = nvvm::MmaOp {
            operand_a_ty: body.types(&a),
            operand_b_ty: body.types(&b),
            operand_c_ty: body.types(&c),
            operand_a: a,
            operand_b: b,
            operand_c: c,
            shape: Attribute::dialect_with("nvvm.shape", format_args!("m = {m}, n = {n}, k = {k}")),
            int_overflow_behavior: int.then(|| Attribute::dialect("nvvm.mma_int_overflow", "<satfinite>")),
            layout_a: Attribute::dialect("nvvm.mma_layout", "<row>"),
            layout_b: Attribute::dialect("nvvm.mma_layout", "<col>"),
            multiplicand_a_ptx_type: Some(pa.into()),
            multiplicand_b_ptx_type: Some(pb.into()),
            res: intrinsic,
            ..Default::default()
        };
        let r = cr.emit(mma);
        let r = Self::intrinsic_to_fragment(cr, &desired, r);
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn sparse_asm(shape: [i64; 3], sizes: [usize; 3], [pa, pb, pc, pd]: [MmaType; 4], int: bool, selector: i64) -> String {
        let [m, n, k] = shape;
        let mut s = format!("mma.sp.sync.aligned.m{m}n{n}k{k}.row.col.");
        if int {
            s.push_str("satfinite.");
        }
        s.push_str(&format!("{}.{}.{}.{} ", pd.name(), pa.name(), pb.name(), pc.name()));
        let [na, nb, nc] = sizes;
        let mut arg = 0;
        for size in [nc, na, nb, nc] {
            s.push('{');
            for i in 0..size {
                s.push_str(&format!("${arg}{}", if i + 1 < size { "," } else { "" }));
                arg += 1;
            }
            s.push_str("},");
        }
        s.push_str(&format!("${arg},0x{selector};"));
        s
    }

    #[convert(nvgpu::MmaSparseSyncOp)]
    fn mma_sparse<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, mma: nvgpu::MmaSparseSyncOp<'a>) -> bool {
        let Some((pa, pb, pc, int)) = Self::mma_types(cr, op, false, mma.tf32_enabled) else { return false };
        let Some(shape) = Self::mma_shape(&mma.mma_shape) else { return false };
        let selector = mma.sparsity_selector.as_ref().and_then(Self::int).unwrap_or(0);
        let res = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(desired) = cr.converted(&res) else { return false };
        if Self::ty(cr, operands[3][0]) != Type::vector(&[2], &[false], Type::int(16)) {
            return false;
        }
        cr.rw.set_before(op);
        let a = Self::unpack(cr, operands[0][0], pa);
        let b = Self::unpack(cr, operands[1][0], pb);
        let c = Self::unpack(cr, operands[2][0], pc);
        let intrinsic = Self::intrinsic_result(&desired);
        let meta = Self::op1(cr, crate::map_target!(mlirformat::llvm::BitcastOp), operands[3][0], Type::int(32));
        let asm = Self::sparse_asm(shape, [a.len(), b.len(), c.len()], [pa, pb, pc, pc], int, selector);
        let mut constraints = String::new();
        for _ in 0..c.len() {
            constraints.push_str("=r,");
        }
        for _ in 0..a.len() + b.len() + c.len() {
            constraints.push_str("r,");
        }
        constraints.push('r');
        let mut args = a;
        args.extend(b);
        args.extend(c);
        args.push(meta);
        let r = cr.emit(llvm::InlineAsmOp {
            operands_ty: cr.rw.body.types(&args),
            operands: args,
            asm_string: Attribute::str(&asm),
            constraints: Attribute::str(&constraints),
            has_side_effects: true,
            tail_call_kind: Some(Attribute::dialect("llvm.tailcallkind", "<none>")),
            asm_dialect: Some(llvm::AsmDialect::Att),
            res: vec![intrinsic],
            ..Default::default()
        });
        let r = Self::intrinsic_to_fragment(cr, &desired, r);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(nvgpu::DeviceAsyncCopyOp)]
    fn async_copy<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, copy: nvgpu::DeviceAsyncCopyOp<'a>) -> bool {
        let g = Self::groups(cr, op, operands);
        let orig = cr.rw.body[op].operands().clone();
        let src_at = g[0].len() + g[1].len();
        let (Some(dst_s), Some(src_s)) = (Self::memref(cr, orig[0]), Self::memref(cr, orig[src_at])) else { return false };
        if o.address_space(&dst_s).is_none() || o.address_space(&src_s).is_none() {
            return false;
        }
        let Some(dst_elements) = Self::int(&copy.dst_elements) else { return false };
        let (Some(dst_bits), Some(src_bits)) = (dst_s.elem.bit_width(), src_s.elem.bit_width()) else { return false };
        let size = i64::from(dst_bits) * dst_elements / 8;
        let bypass = copy.bypass_l1;
        cr.rw.set_before(op);
        let Some(dst) = Self::element_ptr(cr, o, orig[0], g[0][0][0], &Self::firsts(g[1])) else { return false };
        let Some(src) = Self::element_ptr(cr, o, orig[src_at], g[2][0][0], &Self::firsts(g[3])) else { return false };
        let src = Self::op1(cr, crate::map_target!(mlirformat::llvm::AddrSpaceCastOp), src, LlvmType::Ptr(1).into());
        let mut cp_size = Vec::new();
        if let Some(n) = g.get(4).and_then(|e| e.first()).and_then(|v| v.first()).copied() {
            let c3 = Self::c(cr, 3, 32);
            let bits = Self::c(cr, i64::from(src_bits), 32);
            let n = cr.emit(llvm::TruncOp { arg: n, overflow_flags: Some(Attribute::i32(0)), arg_ty: cr.ty(n), res: Type::int(32), ..Default::default() });
            let mul = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), bits, n);
            cp_size.push(Self::op2(cr, crate::map_target!(mlirformat::llvm::LShrOp), mul, c3));
        }
        let modifier = if bypass && size == 16 { "<load_cache_modifier cg>" } else { "<load_cache_modifier ca>" };
        cr.rw.emit(nvvm::CpAsyncOp {
            dst,
            src,
            cp_size,
            size: Attribute::i32(size),
            modifier: Attribute::dialect("nvvm", modifier),
            dst_ty: cr.ty(dst),
            src_ty: cr.ty(src),
            cp_size_ty: Type::int(32),
            ..Default::default()
        });
        let zero = Self::c(cr, 0, 32);
        cr.replace(op, vec![vec![zero]]);
        true
    }

    #[convert(nvgpu::DeviceAsyncCreateGroupOp)]
    fn async_create_group<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::DeviceAsyncCreateGroupOp<'a>) -> bool {
        cr.rw.set_before(op);
        cr.rw.emit(nvvm::CpAsyncCommitGroupOp { ..Default::default() });
        let zero = Self::c(cr, 0, 32);
        cr.replace(op, vec![vec![zero]]);
        true
    }

    #[convert(nvgpu::DeviceAsyncWaitOp)]
    fn async_wait<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, wait: nvgpu::DeviceAsyncWaitOp<'a>) -> bool {
        let n = wait.num_groups.as_ref().and_then(Self::int).unwrap_or(0);
        cr.rw.set_before(op);
        cr.rw.emit(nvvm::CpAsyncWaitGroupOp { n: Attribute::i32(n), ..Default::default() });
        cr.erase(op);
        true
    }

    #[convert(nvgpu::MBarrierCreateOp)]
    fn mbarrier_create<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::MBarrierCreateOp<'a>) -> bool {
        let res = cr.rw.body[op].results[0];
        let Some(NvgpuType::MbarrierGroup { shared, barriers }) = Self::nv(cr, res) else { return false };
        let ty = Type::Shaped(alloc::boxed::Box::new(NvgpuType::mbarrier_memref(shared, barriers)));
        let Some(func) = cr.rw.body.parent_op(op) else { return false };
        let body = &cr.rw.body;
        let mut m = func;
        let mut module = None;
        let mut gpu = None;
        while let Some(p) = body.parent_op(m) {
            if gpu.is_none() && body[p].is::<mlirformat::gpu::GPUModuleOp>() {
                gpu = Some(p);
            }
            if module.is_none() && body[p].is::<mlirformat::builtin::ModuleOp>() {
                module = Some(p);
            }
            m = p;
        }
        let Some(module) = gpu.or(module) else { return false };
        let mut name = String::from("__mbarrier");
        let mut k = 0;
        while cr.rw.body.lookup(module, &name).is_some() {
            name = format!("__mbarrier_{k}");
            k += 1;
        }
        let saved = cr.rw.ip;
        let block = cr.rw.body.top_block(module);
        cr.rw.set_start(block);
        let loc = cr.rw.body[func].loc().clone();
        cr.rw.emit(memref::GlobalOp {
            sym_name: Attribute::str(&name),
            sym_visibility: Some(Attribute::str("private")),
            type_: Attribute::Type(ty.clone()),
            alignment: Some(Attribute::i64(8)),
            loc,
            ..Default::default()
        });
        cr.rw.ip = saved;
        cr.replace_by(op, memref::GetGlobalOp { name: Attribute::SymbolRef(vec![name.into()]), result: ty, ..Default::default() });
        true
    }

    #[convert(nvgpu::MBarrierGetOp)]
    fn mbarrier_get<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierGetOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        let res = Self::ty(cr, cr.rw.body[op].results[0]);
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[1][0]) else { return false };
        let r = Self::op1(cr, crate::map_target!(mlirformat::llvm::PtrToIntOp), p, res);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(nvgpu::MBarrierInitOp)]
    fn mbarrier_init<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierInitOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[2][0]) else { return false };
        let count = Self::trunc32(cr, operands[1][0]);
        let mut args = vec![p, count];
        args.extend(operands.get(3).and_then(|v| v.first()));
        { let o_: &[ValueId] = &args; cr.replace_by(op, nvvm::MBarrierInitOp { addr: o_[0], count: o_[1], predicate: o_[2..].to_vec(), addr_ty: cr.ty(o_[0]), count_ty: Type::int(32), predicate_ty: Type::I1, ..Default::default() }) };
        true
    }

    #[convert(nvgpu::MBarrierArriveOp)]
    fn mbarrier_arrive<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierArriveOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[1][0]) else { return false };
        let arrive = nvvm::MBarrierArriveOp { addr: p, scope: Some(Self::mem_scope("cta")), relaxed: Some(Attribute::Bool(false)), addr_ty: cr.ty(p), count_ty: Type::int(32), res: vec![Type::int(64)], ..Default::default() };
        cr.replace_by(op, arrive);
        true
    }

    #[convert(nvgpu::MBarrierArriveNoCompleteOp)]
    fn mbarrier_arrive_nocomplete<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierArriveNoCompleteOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[1][0]) else { return false };
        let count = Self::trunc32(cr, operands[2][0]);
        cr.replace_by(op, nvvm::MBarrierArriveNocompleteOp { addr: p, count, addr_ty: cr.ty(p), count_ty: Type::int(32), res: Type::int(64), ..Default::default() });
        true
    }

    #[convert(nvgpu::MBarrierTestWaitOp)]
    fn mbarrier_test_wait<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierTestWaitOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[2][0]) else { return false };
        let state = operands[1][0];
        let wait = nvvm::MBarrierTestWaitOp { addr: p, state_or_phase: state, scope: Some(Self::mem_scope("cta")), relaxed: Some(Attribute::Bool(false)), addr_ty: cr.ty(p), state_or_phase_ty: cr.ty(state), res: Type::int(1), ..Default::default() };
        cr.replace_by(op, wait);
        true
    }

    #[convert(nvgpu::MBarrierArriveExpectTxOp)]
    fn mbarrier_arrive_expect_tx<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierArriveExpectTxOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[2][0]) else { return false };
        let tx = Self::trunc32(cr, operands[1][0]);
        let predicate: Vec<ValueId> = operands.get(3).and_then(|v| v.first()).copied().into_iter().collect();
        let res = if predicate.is_empty() { vec![Type::int(64)] } else { Vec::new() };
        cr.rw.emit(nvvm::MBarrierArriveExpectTxOp {
            addr: p,
            txcount: tx,
            predicate,
            scope: Some(Self::mem_scope("cta")),
            relaxed: Some(Attribute::Bool(false)),
            addr_ty: cr.ty(p),
            txcount_ty: Type::int(32),
            predicate_ty: Type::I1,
            res,
            ..Default::default()
        });
        cr.erase(op);
        true
    }

    #[convert(nvgpu::MBarrierTryWaitParityOp)]
    fn mbarrier_try_wait_parity<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::MBarrierTryWaitParityOp<'a>) -> bool {
        let group = cr.rw.body[op].operands()[0];
        cr.rw.set_before(op);
        let Some(p) = Self::mbarrier_ptr(cr, o, group, operands[0][0], operands[3][0]) else { return false };
        let ticks = Self::trunc32(cr, operands[2][0]);
        let phase = Self::op1(cr, crate::map_target!(mlirformat::llvm::ZExtOp), operands[1][0], Type::int(32));
        cr.replace_by(op, nvvm::MBarrierTryWaitParityOp { addr: p, phase, ticks, addr_ty: cr.ty(p), phase_ty: Type::int(32), ticks_ty: Type::int(32), ..Default::default() });
        true
    }

    #[convert(nvgpu::TmaAsyncLoadOp)]
    fn tma_load<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::TmaAsyncLoadOp<'a>) -> bool {
        let g = Self::groups(cr, op, operands);
        let orig = cr.rw.body[op].operands().clone();
        let (dst, bars, desc, coords, id) = (g[0][0][0], g[1][0][0], g[2][0][0], Self::firsts(g[3]), g[4][0][0]);
        let (mask, pred) = (Self::firsts(g[5]), Self::firsts(g[6]));
        cr.rw.set_before(op);
        let Some(dest) = Self::element_ptr(cr, o, orig[0], dst, &[]) else { return false };
        let dest = Self::op1(cr, crate::map_target!(mlirformat::llvm::AddrSpaceCastOp), dest, LlvmType::Ptr(7).into());
        let Some(bar) = Self::mbarrier_ptr(cr, o, orig[1], bars, id) else { return false };
        let coords: Vec<ValueId> = coords.into_iter().map(|c| Self::trunc32(cr, c)).collect();
        let load = nvvm::CpAsyncBulkTensorGlobalToSharedClusterOp {
            dst_mem: dest,
            tma_descriptor: desc,
            coordinates: coords,
            mbar: bar,
            multicast_mask: mask,
            predicate: pred,
            mode: Some(Attribute::dialect("nvvm.tma_load_mode", "<tile>")),
            is_c_t_a_only: Some(Attribute::Bool(false)),
            dst_mem_ty: cr.ty(dest),
            tma_descriptor_ty: cr.ty(desc),
            coordinates_ty: Type::int(32),
            mbar_ty: cr.ty(bar),
            im2col_offsets_ty: Type::int(16),
            multicast_mask_ty: Type::int(16),
            l2_cache_hint_ty: Type::int(64),
            predicate_ty: Type::I1,
            ..Default::default()
        };
        cr.replace_by(op, load);
        true
    }

    #[convert(nvgpu::TmaAsyncStoreOp)]
    fn tma_store<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::TmaAsyncStoreOp<'a>) -> bool {
        let g = Self::groups(cr, op, operands);
        let orig = cr.rw.body[op].operands().clone();
        let (src, desc, coords, pred) = (g[0][0][0], g[1][0][0], Self::firsts(g[2]), Self::firsts(g[3]));
        cr.rw.set_before(op);
        let Some(src) = Self::element_ptr(cr, o, orig[0], src, &[]) else { return false };
        let coords: Vec<ValueId> = coords.into_iter().map(|c| Self::trunc32(cr, c)).collect();
        let store = nvvm::CpAsyncBulkTensorSharedCTAToGlobalOp {
            tma_descriptor: desc,
            src_mem: src,
            coordinates: coords,
            predicate: pred,
            mode: Some(Attribute::dialect("nvvm.tma_store_mode", "<tile>")),
            tma_descriptor_ty: cr.ty(desc),
            src_mem_ty: cr.ty(src),
            coordinates_ty: Type::int(32),
            l2_cache_hint_ty: Type::int(64),
            predicate_ty: Type::I1,
            ..Default::default()
        };
        cr.replace_by(op, store);
        true
    }

    #[convert(nvgpu::TmaCreateDescriptorOp)]
    fn tma_create_descriptor<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::TmaCreateDescriptorOp<'a>) -> bool {
        let (tensor, res) = (cr.rw.body[op].operands()[0], cr.rw.body[op].results[0]);
        let Some(data_type) = tensor_map_data_type(Self::ty(cr, tensor).element_type()) else { return false };
        let Some(NvgpuType::TensorMap { swizzle, l2promo, oob, interleave, .. }) = Self::nv(cr, res) else { return false };
        let ptr: Type<'_> = LlvmType::ptr();
        cr.rw.set_before(op);
        let elem = Self::c64(cr, data_type);
        let desc = operands[0][0];
        let rank = cr.extract(desc, &[0]);
        let dptr = cr.extract(desc, &[1]);
        let five = Self::c64(cr, 5);
        let boxes = cr.emit(llvm::AllocaOp { array_size: five, elem_type: Attribute::Type(Type::int(64)), array_size_ty: cr.ty(five), res: ptr.clone(), ..Default::default() });
        for (i, v) in Self::firsts(&operands[1..]).into_iter().enumerate() {
            let idx = Self::c64(cr, i as i64);
            let gep = MemrefToLlvm::gep(cr, ptr.clone(), ptr.clone(), boxes, &[crate::LlvmGep::V(idx)], 0);
            cr.rw.emit(llvm::StoreOp { value: v, addr: gep, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty: cr.rw.body[v].ty.clone(), addr_ty: cr.rw.body[gep].ty.clone(), ..Default::default() });
        }
        let mut args = vec![rank, dptr, elem];
        for v in [interleave, swizzle as i64, l2promo, oob] {
            args.push(Self::c64(cr, v));
        }
        args.push(boxes);
        let name = "mgpuTensorMapEncodeTiledMemref";
        let Some(module) = cr.rw.body.parent_op(op).and_then(|f| Self::enclosing_module(cr, f)) else { return false };
        if cr.rw.body.lookup(module, name).is_none() {
            let i64t = Type::int(64);
            let fty: Type<'_> = LlvmType::Func { ret: ptr.clone().into(), params: vec![i64t.clone(), ptr.clone(), i64t.clone(), i64t.clone(), i64t.clone(), i64t.clone(), i64t, ptr.clone()], vararg: false }.into();
            let saved = cr.rw.ip;
            let block = cr.rw.body.top_block(module);
            cr.rw.set_end(block);
            let body = cr.rw.new_region();
            cr.rw.emit(crate::func_op(name, fty, body));
            cr.rw.ip = saved;
        }
        let call = cr.llvm_call(name, &args, &[ptr]);
        let r = cr.rw.body[call].results[0];
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn enclosing_module(cr: &Cr<'_, '_, '_>, mut op: OpId) -> Option<OpId> {
        let body = &cr.rw.body;
        loop {
            if body[op].is::<mlirformat::builtin::ModuleOp>() {
                return Some(op);
            }
            op = body.parent_op(op)?;
        }
    }

    #[convert(nvgpu::TmaFenceOp)]
    fn tma_fence<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::TmaFenceOp<'a>) -> bool {
        cr.rw.set_before(op);
        let size = Self::c(cr, 128, 32);
        cr.replace_by(op, nvvm::FenceProxyAcquireOp { addr: operands[0][0], size, scope: Self::mem_scope("sys"), from_proxy: Some(Attribute::dialect("nvvm.proxy_kind", "<generic>")), to_proxy: Some(Attribute::dialect("nvvm.proxy_kind", "<tensormap>")), addr_ty: cr.ty(operands[0][0]), size_ty: Type::int(32), ..Default::default() });
        true
    }

    #[convert(nvgpu::TmaPrefetchOp)]
    fn tma_prefetch<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::TmaPrefetchOp<'a>) -> bool {
        let args: Vec<ValueId> = operands.iter().filter_map(|v| v.first().copied()).collect();
        { let o_: &[ValueId] = &args; cr.replace_by(op, nvvm::PrefetchOp { addr: o_[0], predicate: o_[1..].to_vec(), tensormap: true, addr_ty: cr.ty(o_[0]), predicate_ty: Type::I1, ..Default::default() }) };
        true
    }

    #[convert(nvgpu::WarpgroupGenerateDescriptorOp)]
    fn warpgroup_descriptor<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: nvgpu::WarpgroupGenerateDescriptorOp<'a>) -> bool {
        let (tensor, map) = (cr.rw.body[op].operands()[0], cr.rw.body[op].operands()[1]);
        let Some(NvgpuType::TensorMap { swizzle, tensor: mt, .. }) = Self::nv(cr, map) else { return false };
        let (layout, sw): (i64, i64) = match swizzle {
            Swizzle::B128 => (128, 1),
            Swizzle::B64 => (64, 2),
            Swizzle::B32 => (32, 3),
            Swizzle::None => (1, 0),
        };
        let Some(size_n) = mt.dims().and_then(|d| d.first().copied()) else { return false };
        cr.rw.set_before(op);
        let k = |cr: &mut Cr<'_, '_, '_>, v: i64| cr.llvm_constant(Attribute::i64(v), Type::int(64));
        let stride = k(cr, (layout << 3) >> EXCLUDE_4LSB);
        let lead = k(cr, (size_n * layout) >> EXCLUDE_4LSB);
        let Some(base) = Self::element_ptr(cr, o, tensor, operands[0][0], &[]) else { return false };
        let base = Self::op1(cr, crate::map_target!(mlirformat::llvm::PtrToIntOp), base, Type::int(64));
        let shl = |cr: &mut Cr<'_, '_, '_>, v: ValueId, s: i64| {
            let c = k(cr, s);
            Self::arith(cr, crate::map_target!(mlirformat::llvm::ShlOp), v, c)
        };
        let t = shl(cr, base, 46);
        let c50 = k(cr, 50);
        let base14 = Self::op2(cr, crate::map_target!(mlirformat::llvm::LShrOp), t, c50);
        let mut dsc = k(cr, 0);
        let fields = [(None, sw, 62), (None, 0, 49), (Some(stride), 0, 32), (Some(lead), 0, 16), (Some(base14), 0, 0)];
        for (v, c, bit) in fields {
            let v = match v {
                Some(v) => v,
                None => k(cr, c),
            };
            let s = shl(cr, v, bit);
            dsc = Self::op2(cr, crate::map_target!(mlirformat::llvm::OrOp), dsc, s);
        }
        cr.replace(op, vec![vec![dsc]]);
        true
    }

    fn wg_tensor(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<Type<'static>> {
        match Self::nv(cr, v)? {
            NvgpuType::WarpgroupDescriptor { tensor } => Some(tensor),
            _ => None,
        }
    }

    #[convert(nvgpu::WarpgroupMmaOp)]
    fn warpgroup_mma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, mma: nvgpu::WarpgroupMmaOp<'a>) -> bool {
        let orig = cr.rw.body[op].operands().clone();
        let (Some(ta), Some(tb)) = (Self::wg_tensor(cr, orig[0]), Self::wg_tensor(cr, orig[1])) else { return false };
        let Some(NvgpuType::WarpgroupAccumulator { fragmented }) = Self::nv(cr, orig[2]) else { return false };
        let (Some(da), Some(db)) = (ta.dims(), tb.dims()) else { return false };
        let (ea, eb, ed) = (ta.element_type().clone(), tb.element_type().clone(), fragmented.element_type().clone());
        let (total_m, total_n, total_k) = (da[0], db[1], da[1]);
        let wk: i64 = match &ea {
            Type::Float(FloatKind::TF32) => 8,
            Type::Float(FloatKind::F16 | FloatKind::BF16) => 16,
            Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2) | Type::Integer { width: 16, .. } => 32,
            Type::Integer { width: 1, .. } => 256,
            _ => return false,
        };
        let (wm, wn) = (64, total_n);
        let (it_m, it_n, it_k) = (total_m / wm, total_n / wn, total_k / wk);
        let (Some(type_a), Some(type_b), Some(type_d)) = (wgmma_type(&ea, false), wgmma_type(&eb, false), wgmma_type(&ed, true)) else { return false };
        let (Some(ba), Some(bb)) = (ea.bit_width(), eb.bit_width()) else { return false };
        let (byte_a, byte_b) = (i64::from(ba / 8), i64::from(bb / 8));
        let layout = |t: bool| Attribute::dialect("nvvm.mma_layout", if t { "<col>" } else { "<row>" });
        let (lay_a, lay_b) = (layout(mma.transpose_a), layout(!mma.transpose_b));
        let wait = mma.wait_group.as_ref().and_then(Self::int).unwrap_or(1);
        let (desc_a, desc_b, mat_c) = (operands[0][0], operands[1][0], operands[2][0]);
        cr.rw.set_before(op);
        cr.rw.emit(nvvm::WgmmaFenceAlignedOp { ..Default::default() });
        let c_ty = Self::ty(cr, mat_c);
        let mut result = cr.poison(c_ty.clone());
        let mut results = Vec::new();
        for i in 0..it_m {
            let mut c = cr.extract(mat_c, &[i]);
            for _j in 0..it_n {
                for k in 0..it_k {
                    let inc_a = (((wk * k) + (total_k * da[1] * i)) * byte_a) >> EXCLUDE_4LSB;
                    let a = if inc_a == 0 {
                        desc_a
                    } else {
                        let v = Self::c64(cr, inc_a);
                        Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), desc_a, v)
                    };
                    let inc_b = (db[0] * wk * k * byte_b) >> EXCLUDE_4LSB;
                    let b = if inc_b == 0 {
                        desc_b
                    } else {
                        let v = Self::c64(cr, inc_b);
                        Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), desc_b, v)
                    };
                    let t = Self::ty(cr, c);
                    c = cr.emit(nvvm::WgmmaMmaAsyncOp { inouts: c, descriptor_a: a, descriptor_b: b, shape: Attribute::dialect_with("nvvm.shape", format_args!("m = {wm}, n = {wn}, k = {wk}")), type_a: Attribute::dialect_with("nvvm.wgmma_type", type_a), type_b: Attribute::dialect_with("nvvm.wgmma_type", type_b), type_d: Attribute::dialect_with("nvvm.wgmma_type", type_d), scale_d: Attribute::dialect("nvvm.wgmma_scale_out", "<one>"), scale_a: Attribute::dialect("nvvm.wgmma_scale_in", "<one>"), scale_b: Attribute::dialect("nvvm.wgmma_scale_in", "<one>"), layout_a: lay_a.clone(), layout_b: lay_b.clone(), satfinite: Some(Attribute::dialect("nvvm.mma_int_overflow", "<wrapped>")), inouts_ty: cr.ty(c), descriptor_a_ty: Type::int(64), descriptor_b_ty: Type::int(64), results: t, ..Default::default() });
                }
            }
            results.push(c);
        }
        for (i, r) in results.into_iter().enumerate() {
            result = cr.insert_value(result, r, &[i as i64]);
        }
        cr.rw.emit(nvvm::WgmmaGroupSyncAlignedOp { ..Default::default() });
        cr.rw.emit(nvvm::WgmmaWaitGroupSyncOp { group: Attribute::i64(wait), ..Default::default() });
        cr.replace(op, vec![vec![result]]);
        true
    }

    fn store_fragment(cr: &mut Cr<'_, '_, '_>, d: ValueId, memref: ValueId, offset: i64) {
        let i32t = Type::int(32);
        let k = |cr: &mut Cr<'_, '_, '_>, v: i64| Self::c(cr, v, 32);
        let (c1, c2, c4, c8, c16, warp) = (k(cr, 1), k(cr, 2), k(cr, 4), k(cr, 8), k(cr, 16), k(cr, WARP_SIZE));
        let tid = cr.emit(nvvm::ThreadIdXOp { res: i32t, ..Default::default() });
        let lane = Self::op2(cr, crate::map_target!(mlirformat::llvm::URemOp), tid, warp);
        let warp_id = Self::op2(cr, crate::map_target!(mlirformat::llvm::UDivOp), tid, warp);
        let lane4 = Self::op2(cr, crate::map_target!(mlirformat::llvm::UDivOp), lane, c4);
        let lane4mod = Self::op2(cr, crate::map_target!(mlirformat::llvm::URemOp), lane, c4);
        let tj = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), lane4mod, c2);
        let wm = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), warp_id, c16);
        let mut ti = Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), lane4, wm);
        if offset != 0 {
            let o = k(cr, offset);
            ti = Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), ti, o);
        }
        let members = match LlvmType::try_from(&Self::ty(cr, d)) {
            Ok(LlvmType::Struct { body: Some(b), .. }) => b.len(),
            _ => 0,
        };
        let stores = members / 4;
        let index_cast = |cr: &mut Cr<'_, '_, '_>, v: ValueId| cr.emit(arith::IndexCast { input: v, in_ty: cr.ty(v), out: Type::Index, ..Default::default() });
        for i in 0..2 {
            let ci = k(cr, i as i64);
            let m = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), ci, c8);
            let idx = Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), ti, m);
            for j in 0..stores {
                let cj = k(cr, j as i64);
                let m = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), cj, c8);
                let idy = Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), tj, m);
                let at = (i * 2 + j * 4) as i64;
                let x = index_cast(cr, idx);
                let y0 = index_cast(cr, idy);
                let y1 = Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), idy, c1);
                let y1 = index_cast(cr, y1);
                let d0 = cr.extract(d, &[at]);
                let d1 = cr.extract(d, &[at + 1]);
                for (v, y) in [(d0, y0), (d1, y1)] {
                    cr.rw.emit(memref::StoreOp { value: v, memref, indices: alloc::vec![x, y], nontemporal: Some(Attribute::Bool(false)), value_ty: cr.rw.body[v].ty.clone(), memref_ty: cr.rw.body[memref].ty.clone(), indices_ty: Type::Index, ..Default::default() });
                }
            }
        }
    }

    #[convert(nvgpu::WarpgroupMmaStoreOp)]
    fn warpgroup_store<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::WarpgroupMmaStoreOp<'a>) -> bool {
        let d = operands[0][0];
        let memref = cr.rw.body[op].operands()[1];
        let Ok(LlvmType::Struct { body: Some(blocks), .. }) = LlvmType::try_from(&Self::ty(cr, d)) else { return false };
        let sizes: Vec<usize> = blocks.iter().map(|b| match LlvmType::try_from(b) {
            Ok(LlvmType::Struct { body: Some(m), .. }) => m.len(),
            _ => 0,
        }).collect();
        cr.rw.set_before(op);
        let mut offset = 0;
        for (i, n) in sizes.into_iter().enumerate() {
            let inner = cr.extract(d, &[i as i64]);
            Self::store_fragment(cr, inner, memref, offset);
            offset += n as i64;
        }
        cr.erase(op);
        true
    }

    #[convert(nvgpu::WarpgroupMmaInitAccumulatorOp)]
    fn warpgroup_init<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::WarpgroupMmaInitAccumulatorOp<'a>) -> bool {
        let res = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(pack) = cr.converted(&res) else { return false };
        let Ok(LlvmType::Struct { body: Some(blocks), .. }) = LlvmType::try_from(&pack) else { return false };
        let blocks: Vec<Type<'_>> = blocks.to_vec();
        let Some(Ok(LlvmType::Struct { body: Some(m), .. })) = blocks.first().map(LlvmType::try_from) else { return false };
        let Some(elem) = m.first().cloned() else { return false };
        let zero_attr = match &elem {
            Type::Float(_) => Attribute::Float { lit: "0.000000e+00".into(), ty: Some(elem.clone()) },
            _ => Attribute::of_int(0, elem.clone()),
        };
        cr.rw.set_before(op);
        let zero = cr.llvm_constant(zero_attr, elem);
        let mut packed = cr.poison(pack);
        let mut inner = Vec::new();
        for (i, b) in blocks.iter().enumerate() {
            let n = match LlvmType::try_from(b) {
                Ok(LlvmType::Struct { body: Some(m), .. }) => m.len(),
                _ => 0,
            };
            let mut s = cr.extract(packed, &[i as i64]);
            for k in 0..n {
                s = cr.insert_value(s, zero, &[k as i64]);
            }
            inner.push(s);
        }
        for (i, s) in inner.into_iter().enumerate() {
            packed = cr.insert_value(packed, s, &[i as i64]);
        }
        cr.replace(op, vec![vec![packed]]);
        true
    }

    #[rewrite(nvgpu::TruncfOp, name = "NvgpuTruncfCanonicalize")]
    fn truncf_canonicalize<'a>(rw: &mut crate::Rewriter<'_, '_>, op: OpId, _: nvgpu::TruncfOp<'a>) -> bool {
        Self::canonicalize_fp(rw, op, true)
    }

    #[rewrite(nvgpu::ExtfOp, name = "NvgpuExtfCanonicalize")]
    fn extf_canonicalize<'a>(rw: &mut crate::Rewriter<'_, '_>, op: OpId, _: nvgpu::ExtfOp<'a>) -> bool {
        Self::canonicalize_fp(rw, op, false)
    }

    #[convert(nvgpu::TruncfOp)]
    fn truncf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, trunc: nvgpu::TruncfOp<'a>) -> bool {
        let random = operands.get(1).and_then(|g| g.first().copied());
        Self::lower_truncf(cr, op, operands[0][0], random, &trunc)
    }

    #[convert(nvgpu::ExtfOp)]
    fn extf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, ext: nvgpu::ExtfOp<'a>) -> bool {
        Self::lower_extf(cr, op, operands[0][0], &ext)
    }

    fn rcp_1d<'a>(cr: &mut Cr<'_, 'a, '_>, t: Type<'a>, v: ValueId) -> ValueId {
        let n = t.element_count().unwrap_or(0);
        let mut out = cr.poison(t.clone());
        for i in 0..n as i64 {
            let idx = Self::c(cr, i, 64);
            let e = cr.emit(llvm::ExtractElementOp { vector: v, position: idx, vector_ty: cr.ty(v), position_ty: cr.ty(idx), res: Type::Float(FloatKind::F32), ..Default::default() });
            let r = cr.emit(nvvm::RcpApproxFtzF32Op { arg: e, arg_ty: cr.ty(e), res: Type::Float(FloatKind::F32), ..Default::default() });
            out = cr.emit(llvm::InsertElementOp { vector: out, value: r, position: idx, value_ty: cr.ty(r), position_ty: cr.ty(idx), res: t.clone(), ..Default::default() });
        }
        out
    }

    #[convert(nvgpu::RcpOp)]
    fn rcp<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: nvgpu::RcpOp<'a>) -> bool {
        let src = operands[0][0];
        let in_ty = Self::ty(cr, cr.rw.body[op].operands()[0]);
        cr.rw.set_before(op);
        if in_ty.dims().is_some_and(|d| d.len() == 1) {
            let r = Self::rcp_1d(cr, in_ty, src);
            cr.replace(op, vec![vec![r]]);
            return true;
        }
        cr.unroll_vectors(op, &[src], |cr, t, pieces| Self::rcp_1d(cr, t, pieces[0]))
    }
}
