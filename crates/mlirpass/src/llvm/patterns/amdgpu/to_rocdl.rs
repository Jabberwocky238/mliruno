use alloc::vec::Vec;
use mlirformat::amdgpu;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Type};

use crate::patterns;
use alloc::boxed::Box;
use mlirformat::Op;
use crate::{AmdChipset, AmdgpuRocdlOptions, ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{llvm, rocdl};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const GFX950: AmdChipset = AmdChipset::new(9, 5, 0);

const GFX1200: AmdChipset = AmdChipset::new(12, 0, 0);

const GFX90A: AmdChipset = AmdChipset::new(9, 0, 0xa);

const DPP_PERMS: [(&str, u32); 12] = [
    ("quad_perm", 0),
    ("row_shl", 0x100),
    ("row_shr", 0x110),
    ("row_ror", 0x120),
    ("wave_shl", 0x130),
    ("wave_shr", 0x138),
    ("wave_ror", 0x13C),
    ("wave_rol", 0x134),
    ("row_mirror", 0x140),
    ("row_half_mirror", 0x141),
    ("row_bcast_15", 0x142),
    ("row_bcast_31", 0x143),
];

#[derive(Debug, Clone, Copy)]
enum Ordering {
    Acquire = 4,
    Release = 5,
}

/// A gfx12 wait on one counter, made with its count
type MakeWait = for<'a> fn(Attribute<'a>) -> Box<dyn Op<'a> + 'a>;

/// The gfx12 waits, in the order they are made: ds, load, store, exp, tensor
const WAITS: [MakeWait; 5] = [
    |count| Box::new(rocdl::WaitDscntOp { count, ..Default::default() }),
    |count| Box::new(rocdl::WaitLoadcntOp { count, ..Default::default() }),
    |count| Box::new(rocdl::WaitStorecntOp { count, ..Default::default() }),
    |count| Box::new(rocdl::WaitExpcntOp { count, ..Default::default() }),
    |count| Box::new(rocdl::WaitTensorcntOp { count, ..Default::default() }),
];

pub struct AmdgpuToRocdl;

#[patterns(converter, options = AmdgpuRocdlOptions, extra = Self::others)]
impl AmdgpuToRocdl {
    fn others(patterns: &mut crate::ConversionPatterns<'_>, tc: usize, o: AmdgpuRocdlOptions) {
        super::cvt_to_rocdl::AmdgpuCvtToRocdl::populate(patterns, tc, o);
        super::mem_to_rocdl::AmdgpuMemToRocdl::populate(patterns, tc, o);
        super::buffer_to_rocdl::AmdgpuBufferToRocdl::populate(patterns, tc, o);
        super::mma_to_rocdl::AmdgpuMmaToRocdl::populate(patterns, tc, o);
    }

    fn int_attr(a: &Attribute<'_>) -> Option<i64> {
        match a {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }

    /// Whether a unit or bool attribute is set
    fn flag(a: &Option<Attribute<'_>>) -> bool {
        matches!(a, Some(Attribute::Unit | Attribute::Bool(true)))
    }

    #[convert(amdgpu::SchedBarrierOp)]
    fn sched_barrier<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: AmdgpuRocdlOptions, barrier: amdgpu::SchedBarrierOp<'a>) -> bool {
        cr.replace_by(op, rocdl::SchedBarrier { mask: barrier.opts, ..Default::default() });
        true
    }

    fn fence(cr: &mut Cr<'_, '_, '_>, ordering: Ordering) -> OpId {
        let ordering = llvm::AtomicOrdering::try_from(ordering as i64).expect("an llvm atomic ordering");
        let o = cr.rw.emit(llvm::FenceOp { ordering, syncscope: Some(Attribute::str("workgroup")), ..Default::default() });
        cr.rw.body[o].set("llvm.mmra", Attribute::dialect("llvm.mmra_tag", "<\"amdgpu-synchronize-as\":\"local\">"));
        o
    }

    #[convert(amdgpu::LDSBarrierOp)]
    fn lds_barrier<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: AmdgpuRocdlOptions, _: amdgpu::LDSBarrierOp<'a>) -> bool {
        let chipset = o.chipset;
        cr.rw.set_before(op);
        Self::fence(cr, Ordering::Release);
        if chipset < GFX90A {
            let tail = Attribute::dialect("llvm.tailcallkind", "<none>");
            cr.rw.emit(llvm::InlineAsmOp { asm_string: Attribute::str(";;;WARNING: BREAKS DEBUG WATCHES\ns_barrier"), constraints: Attribute::str(""), has_side_effects: true, tail_call_kind: Some(tail), asm_dialect: Some(llvm::AsmDialect::Att), ..Default::default() });
        } else if chipset.major < 12 {
            cr.rw.emit(rocdl::SBarrierOp { ..Default::default() });
        } else {
            cr.rw.emit(rocdl::BarrierSignalOp { id: Attribute::i32(-1), ..Default::default() });
            cr.rw.emit(rocdl::BarrierWaitOp { id: Attribute::of_int((-1).into(), Type::int(16)), ..Default::default() });
        }
        Self::fence(cr, Ordering::Acquire);
        cr.erase(op);
        true
    }

    fn waitcnt(chipset: AmdChipset, vm: i64, exp: i64, lgkm: i64) -> Option<i64> {
        let (exp, vm) = (exp.min(7), vm.min(if chipset.major < 9 { 15 } else { 63 }));
        match chipset.major {
            ..9 => Some(vm | (exp << 4) | (lgkm.min(15) << 8)),
            9 | 10 => Some((vm & 0xF) | ((vm >> 4) << 14) | (exp << 4) | (lgkm.min(if chipset.major == 9 { 15 } else { 63 }) << 8)),
            11 => Some((vm << 10) | exp | (lgkm.min(63) << 4)),
            _ => None,
        }
    }

    #[convert(amdgpu::MemoryCounterWaitOp)]
    fn memory_counter_wait<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: AmdgpuRocdlOptions, wait: amdgpu::MemoryCounterWaitOp<'a>) -> bool {
        let chipset = o.chipset;
        let count = |a: &Option<Attribute<'_>>| a.as_ref().and_then(super::AmdgpuOperands::int_of);
        let [ds, load, store, exp, tensor] = [&wait.ds, &wait.load, &wait.store, &wait.exp, &wait.tensor].map(count);
        if chipset.major >= 12 {
            cr.rw.set_before(op);
            for (make, c) in WAITS.iter().zip([ds, load, store, exp, tensor]) {
                if let Some(c) = c {
                    cr.rw.emit_box(make(Attribute::of_int(c.into(), Type::int(16))));
                }
            }
            cr.erase(op);
            return true;
        }
        if tensor.is_some() {
            return false;
        }
        let or_max = |v: Option<i64>| v.unwrap_or(1024);
        let vm = match (load, store) {
            (Some(l), Some(s)) => l + s,
            (l, s) => or_max(l.or(s)),
        };
        let Some(bits) = Self::waitcnt(chipset, vm, or_max(exp), or_max(ds)) else { return false };
        cr.replace_by(op, rocdl::SWaitcntOp { bitfield: Attribute::i32(bits), ..Default::default() });
        true
    }

    fn dpp_ctrl(dpp: &amdgpu::DPPOp<'_>) -> Option<u32> {
        let Attribute::Extended { ext, .. } = &dpp.kind else { return None };
        let body = ext.inner()?.trim();
        let kind = body.strip_prefix("dpp_perm").map_or(body, str::trim);
        let &(name, base) = DPP_PERMS.iter().find(|(n, _)| *n == kind)?;
        let arg = dpp.perm_argument.clone();
        Some(match (name, arg) {
            ("quad_perm", Some(Attribute::Array(lanes))) => lanes.iter().enumerate().try_fold(0, |acc, (i, l)| match l {
                Attribute::Int { lit, .. } => Some(acc | (lit.parse::<u32>().ok()? << (i * 2))),
                _ => None,
            })?,
            ("row_shl" | "row_shr" | "row_ror", Some(Attribute::Int { lit, .. })) => base + lit.parse::<u32>().ok()?,
            ("quad_perm" | "row_shl" | "row_shr" | "row_ror", _) => return None,
            _ => base,
        })
    }

    fn dword<'a>(cr: &mut Cr<'_, 'a, '_>, mut v: ValueId, w: u32, float: bool, wide: Type<'a>) -> ValueId {
        if w > 16 {
            return v;
        }
        let int = Type::int(w);
        if float {
            v = cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: int.clone(), ..Default::default() });
        }
        let vt = Type::vector(&[i64::from(32 / w)], &[false], int);
        let u = cr.emit(llvm::UndefOp { res: vt.clone(), ..Default::default() });
        let c = cr.llvm_constant(Attribute::i32(0), Type::int(32));
        let v = cr.emit(llvm::InsertElementOp { vector: u, value: v, position: c, value_ty: cr.ty(v), position_ty: cr.ty(c), res: vt, ..Default::default() });
        cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: wide, ..Default::default() })
    }

    #[convert(amdgpu::DPPOp)]
    fn dpp<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: AmdgpuRocdlOptions, dpp: amdgpu::DPPOp<'a>) -> bool {
        let (old, src) = (operands[0][0], operands[1][0]);
        let src_ty = cr.rw.body[cr.rw.body[op].operands()[1]].ty.clone();
        let Some(w) = src_ty.bit_width() else { return false };
        let float = matches!(src_ty, Type::Float(_));
        let wide = match (w < 32, float) {
            (true, _) => Type::int(32),
            (false, true) => src_ty.clone(),
            (false, false) => Type::int(w),
        };
        let int = Type::int(w);
        let (Some(ctrl), Some(row), Some(bank)) = (Self::dpp_ctrl(&dpp), dpp.row_mask.as_ref().and_then(Self::int_attr), dpp.bank_mask.as_ref().and_then(Self::int_attr)) else { return false };
        let bound = Self::flag(&dpp.bound_ctrl);
        cr.rw.set_before(op);
        let src = Self::dword(cr, src, w, float, wide.clone());
        let old = Self::dword(cr, old, w, float, wide.clone());
        let mut r = cr.emit(rocdl::DPPUpdateOp { old, src, dpp_ctrl: Attribute::i32(ctrl.into()), row_mask: Attribute::i32(row), bank_mask: Attribute::i32(bank), bound_ctrl: Attribute::Bool(bound), res: wide.clone(), ..Default::default() });
        if w < 32 {
            r = cr.emit(llvm::TruncOp { arg: r, arg_ty: cr.ty(r), res: int, ..Default::default() });
            if float {
                r = cr.emit(llvm::BitcastOp { arg: r, arg_ty: cr.ty(r), res: src_ty, ..Default::default() });
            }
        }
        cr.replace(op, alloc::vec![alloc::vec![r]]);
        true
    }

    #[convert(amdgpu::SwizzleBitModeOp)]
    fn swizzle_bitmode<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: AmdgpuRocdlOptions, swizzle: amdgpu::SwizzleBitModeOp<'a>) -> bool {
        let src = operands[0][0];
        let (Some(and), Some(or), Some(xor)) = (Self::int_attr(&swizzle.and_mask), Self::int_attr(&swizzle.or_mask), Self::int_attr(&swizzle.xor_mask)) else { return false };
        cr.rw.set_before(op);
        let Some(parts) = cr.decompose(src, Type::int(32), false) else { return false };
        let mask = cr.llvm_constant(Attribute::i32(and | (or << 5) | (xor << 10)), Type::int(32));
        let swizzled: Vec<ValueId> = parts.iter().map(|v| {
            let t = cr.rw.body[*v].ty.clone();
            cr.emit(rocdl::DsSwizzleOp { src: *v, offset: mask, src_ty: Type::int(32), offset_ty: Type::int(32), res: t, ..Default::default() })
        }).collect();
        let ty = cr.rw.body[src].ty.clone();
        let r = cr.compose(&swizzled, ty);
        cr.replace(op, alloc::vec![alloc::vec![r]]);
        true
    }

    #[convert(amdgpu::PermlaneVarOp)]
    fn permlane_var<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, permlane: amdgpu::PermlaneVarOp<'a>) -> bool {
        if o.chipset < GFX1200 {
            return false;
        }
        let (src, selector) = (operands[0][0], operands[1][0]);
        let cross = Self::flag(&permlane.cross);
        let (fi, bound) = (Attribute::Bool(Self::flag(&permlane.fetch_inactive)), Attribute::Bool(Self::flag(&permlane.bound_ctrl)));
        cr.rw.set_before(op);
        let Some(parts) = cr.decompose(src, Type::int(32), false) else { return false };
        let i32t = Type::int(32);
        let permuted: Vec<ValueId> = parts
            .into_iter()
            .map(|v| {
                let (fi, bound_control, ty) = (fi.clone(), bound.clone(), i32t.clone());
                if cross {
                    cr.emit(rocdl::PermlaneX16VarOp { old: v, src0: v, src1: selector, fi, bound_control, old_ty: ty.clone(), src0_ty: ty.clone(), src1_ty: cr.ty(selector), res: ty, ..Default::default() })
                } else {
                    cr.emit(rocdl::Permlane16VarOp { old: v, src0: v, src1: selector, fi, bound_control, old_ty: ty.clone(), src0_ty: ty.clone(), src1_ty: cr.ty(selector), res: ty, ..Default::default() })
                }
            })
            .collect();
        let ty = cr.rw.body[src].ty.clone();
        let r = cr.compose(&permuted, ty);
        cr.replace(op, alloc::vec![alloc::vec![r]]);
        true
    }

    #[convert(amdgpu::PermlaneSwapOp)]
    fn permlane_swap<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, swap: amdgpu::PermlaneSwapOp<'a>) -> bool {
        let chipset = o.chipset;
        if chipset < GFX950 {
            return false;
        }
        let src = operands[0][0];
        let rows32 = match super::AmdgpuOperands::int_of(&swap.row_length) {
            Some(16) => false,
            Some(32) => true,
            _ => return false,
        };
        let (fi, bound) = (Attribute::Bool(Self::flag(&swap.fetch_inactive)), Attribute::Bool(Self::flag(&swap.bound_ctrl)));
        cr.rw.set_before(op);
        let Some(parts) = cr.decompose(src, Type::int(32), false) else { return false };
        let mut permuted = Vec::new();
        for v in parts {
            let t = cr.rw.body[v].ty.clone();
            let pair = LlvmType::literal(alloc::vec![t.clone(), t]);
            let (fi, bound_control) = (fi.clone(), bound.clone());
            let r = if rows32 {
                cr.emit(rocdl::Permlane32SwapOp { old: v, src: v, fi, bound_control, old_ty: cr.ty(v), src_ty: cr.ty(v), res: pair, ..Default::default() })
            } else {
                cr.emit(rocdl::Permlane16SwapOp { old: v, src: v, fi, bound_control, old_ty: cr.ty(v), src_ty: cr.ty(v), res: pair, ..Default::default() })
            };
            let d0 = cr.extract(r, &[0]);
            let d1 = cr.extract(r, &[1]);
            let eq = cr.emit(llvm::ICmpOp { lhs: d0, rhs: v, predicate: llvm::ICmpPredicate::Eq, lhs_ty: cr.ty(d0), res: Type::int(1), ..Default::default() });
            let t = cr.rw.body[d0].ty.clone();
            permuted.push(cr.emit(llvm::SelectOp { condition: eq, true_value: d1, false_value: d0, condition_ty: cr.ty(eq), res: t, ..Default::default() }));
        }
        let ty = cr.rw.body[src].ty.clone();
        let r = cr.compose(&permuted, ty);
        cr.replace(op, alloc::vec![alloc::vec![r]]);
        true
    }
}
