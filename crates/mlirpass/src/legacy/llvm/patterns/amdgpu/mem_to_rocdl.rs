use alloc::vec;
use alloc::vec::Vec;
use mlirformat::amdgpu;

use mlirformat::{Attribute, Shaped, ShapedKind, Type};

use super::AmdgpuOperands;
use crate::patterns;
use crate::{AmdChipset, AmdgpuRocdlOptions, ConversionRewriter, MemrefToLlvm, OpId, ValueId};
use mlirformat::{llvm, rocdl, Op};
use alloc::boxed::Box;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const GFX950: AmdChipset = AmdChipset::new(9, 5, 0);

const GFX1200: AmdChipset = AmdChipset::new(12, 0, 0);

const GFX1250: AmdChipset = AmdChipset::new(12, 5, 0);

/// A rocdl load of the pointer `ptr` (of type `ptr_ty`), its result of type `res`
type MakeLoad = for<'a> fn(ValueId, Type<'a>, Type<'a>) -> Box<dyn Op<'a> + 'a>;

macro_rules! ptr_load {
    ($op:ident) => {
        |ptr, ptr_ty, res| Box::new(rocdl::$op { ptr, ptr_ty, res, ..Default::default() })
    };
}

/// (bits, gfx950 op, gfx1250 op, gfx950 count, gfx1250 count)
const TRANSPOSE_LOADS: [(u32, MakeLoad, MakeLoad, usize, usize); 4] = [
    (4, ptr_load!(ds_read_tr4_b64), ptr_load!(DsLoadTr4_B64), 16, 16),
    (6, ptr_load!(ds_read_tr6_b96), ptr_load!(DsLoadTr6_B96), 16, 16),
    (8, ptr_load!(ds_read_tr8_b64), ptr_load!(DsLoadTr8_B64), 8, 8),
    (16, ptr_load!(ds_read_tr16_b64), ptr_load!(DsLoadTr16_B128), 4, 8),
];

/// (bits, op, gfx1250 only)
const GLOBAL_TRANSPOSE_LOADS: [(u32, MakeLoad, bool); 4] = [
    (4, ptr_load!(GlobalLoadTr4_B64), true),
    (6, ptr_load!(GlobalLoadTr6_B96), true),
    (8, ptr_load!(GlobalLoadTr8_B64), false),
    (16, ptr_load!(GlobalLoadTr8_B128), false),
];

const INBOUNDS_NUW: i64 = 7;

const PREFETCH_HINTS: [(&str, u32); 7] = [("RT", 0), ("NT", 1), ("HT", 2), ("LU", 3), ("NT_RT", 4), ("RT_NT", 5), ("NT_HT", 6)];
const PREFETCH_SCOPES: [(&str, u32); 4] = [("WGP", 0), ("SE", 1), ("DEV", 2), ("SYS", 3)];

const GFX12_TEMPORAL: [&str; 8] = ["", "nt", "ht", "lu", "nt_rt", "rt_nt", "nt_ht", "nt_wb"];
const GFX12_SCOPE: [&str; 4] = ["", "scope_se", "scope_dev", "scope_sys"];

pub struct AmdgpuMemToRocdl;

#[patterns(converter, options = AmdgpuRocdlOptions)]
impl AmdgpuMemToRocdl {
    fn memref<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Option<Shaped<'a>> {
        match &cr.rw.body[v].ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(*s.clone()),
            _ => None,
        }
    }

    fn element_ptr(cr: &mut Cr<'_, '_, '_>, op: OpId, seg: &AmdgpuOperands<'_>, k: usize, g: usize, flags: i64, o: AmdgpuRocdlOptions) -> Option<ValueId> {
        let mem = cr.rw.body[op].operands().get(k).copied()?;
        let s = Self::memref(cr, mem)?;
        let desc = seg.one(g)?;
        let indices: Vec<ValueId> = seg.group(g + 1).collect();
        MemrefToLlvm::strided_ptr(cr, o.llvm, &s, desc, &indices, flags)
    }

    #[convert(amdgpu::TransposeLoadOp)]
    fn transpose_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, _: amdgpu::TransposeLoadOp<'a>) -> bool {
        let new = o.chipset >= GFX1250;
        if o.chipset != GFX950 && !new {
            return false;
        }
        let body = &cr.rw.body;
        let (src, res_ty) = (body[op].operands()[0], body[body[op].results[0]].ty.clone());
        let Some(s) = Self::memref(cr, src) else { return false };
        if s.elem.bit_width().is_none_or(|w| w < 8) {
            return false;
        }
        let (Some(n), Some(w)) = (res_ty.element_count(), res_ty.element_type().bit_width()) else { return false };
        let Some(&(_, old_name, new_name, old_n, new_n)) = TRANSPOSE_LOADS.iter().find(|(bits, ..)| *bits == w) else { return false };
        let (make, want) = if new { (new_name, new_n) } else { (old_name, old_n) };
        if n != want {
            return false;
        }
        let Some(llvm_ty) = cr.converted(&res_ty) else { return false };
        let seg = AmdgpuOperands::new(cr, op, operands);
        cr.rw.set_before(op);
        let Some(ptr) = Self::element_ptr(cr, op, &seg, 0, 0, 0, o) else { return false };
        let raw = Self::transpose_type(n, w, &llvm_ty);
        let mut r = cr.emit_box(make(ptr, cr.ty(ptr), raw.clone()));
        if raw != llvm_ty {
            r = cr.emit(llvm::BitcastOp { arg: r, arg_ty: cr.ty(r), res: llvm_ty, ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn transpose_type<'a>(n: usize, w: u32, llvm: &Type<'a>) -> Type<'a> {
        if w < 16 { Type::vector(&[(n as i64 * i64::from(w)) / 32], &[false], Type::int(32)) } else { llvm.clone() }
    }

    #[convert(amdgpu::GlobalTransposeLoadOp)]
    fn global_transpose_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, _: amdgpu::GlobalTransposeLoadOp<'a>) -> bool {
        if o.chipset < GFX1200 {
            return false;
        }
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let (Some(n), Some(w)) = (res_ty.element_count(), res_ty.element_type().bit_width()) else { return false };
        let Some(&(_, make, gfx1250)) = GLOBAL_TRANSPOSE_LOADS.iter().find(|(bits, ..)| *bits == w) else { return false };
        if gfx1250 && o.chipset < GFX1250 {
            return false;
        }
        let Some(llvm_ty) = cr.converted(&res_ty) else { return false };
        let seg = AmdgpuOperands::new(cr, op, operands);
        cr.rw.set_before(op);
        let Some(ptr) = Self::element_ptr(cr, op, &seg, 0, 0, INBOUNDS_NUW, o) else { return false };
        let r = if w == 16 {
            cr.emit_box(make(ptr, cr.ty(ptr), llvm_ty))
        } else {
            let r = cr.emit_box(make(ptr, cr.ty(ptr), Self::transpose_type(n, w, &llvm_ty)));
            cr.emit(llvm::BitcastOp { arg: r, arg_ty: cr.ty(r), res: llvm_ty, ..Default::default() })
        };
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(amdgpu::GlobalPrefetchOp)]
    fn global_prefetch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, prefetch: amdgpu::GlobalPrefetchOp<'a>) -> bool {
        if o.chipset < GFX1250 {
            return false;
        }
        let case = |a: &Attribute<'_>| match a {
            Attribute::Extended { ext, .. } => ext.body.as_deref().and_then(|s| s.trim_end_matches('>').split_whitespace().last()).map(alloc::string::String::from),
            _ => None,
        };
        let speculative = prefetch.speculative;
        let (Some(hint), Some(scope)) = (case(&prefetch.temporal_hint), case(&prefetch.cache_scope)) else { return false };
        let (Some(&(_, mut h)), Some(&(_, sc))) = (PREFETCH_HINTS.iter().find(|(n, _)| *n == hint), PREFETCH_SCOPES.iter().find(|(n, _)| *n == scope)) else { return false };
        if matches!(hint.as_str(), "RT" | "HT") && !speculative {
            h |= 1;
        }
        let names: Vec<&str> = [GFX12_TEMPORAL[h as usize], GFX12_SCOPE[sc as usize]].into_iter().filter(|n| !n.is_empty()).collect();
        let policy = if names.is_empty() { alloc::string::String::from("none") } else { names.join("|") };
        let seg = AmdgpuOperands::new(cr, op, operands);
        cr.rw.set_before(op);
        let Some(ptr) = Self::element_ptr(cr, op, &seg, 0, 0, if speculative { 0 } else { INBOUNDS_NUW }, o) else { return false };
        let cache_policy = Some(Attribute::dialect_with("rocdl", format_args!("gfx12_cache_policy {policy}")));
        cr.replace_by(op, rocdl::GlobalPrefetchOp { ptr, cache_policy, ptr_ty: cr.ty(ptr), ..Default::default() });
        true
    }

    #[convert(amdgpu::GatherToLDSOp)]
    fn gather_to_lds<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, gather: amdgpu::GatherToLDSOp<'a>) -> bool {
        if !(9..=10).contains(&o.chipset.major) {
            return false;
        }
        let Attribute::Type(t) = &gather.transfer_type else { return false };
        let Some(width) = t.element_count().zip(t.element_type().bit_width()).map(|(n, w)| n as u32 * w / 8) else { return false };
        if ![1, 2, 4, 12, 16].contains(&width) || (o.chipset != GFX950 && width >= 12) {
            return false;
        }
        let seg = AmdgpuOperands::new(cr, op, operands);
        let dst = seg.groups.first().map_or(0, |g| g.len()) + seg.groups.get(1).map_or(0, |g| g.len());
        cr.rw.set_before(op);
        let (Some(src), Some(dst)) = (Self::element_ptr(cr, op, &seg, 0, 0, 0, o), Self::element_ptr(cr, op, &seg, dst, 2, 0, o)) else { return false };
        let i32a = |v: u32| Attribute::i32(v.into());
        let (global_ptr_ty, lds_ptr_ty) = (cr.ty(src), cr.ty(dst));
        if gather.async_ {
            cr.replace_by(op, rocdl::LoadAsyncToLDSOp { global_ptr: src, lds_ptr: dst, size: i32a(width), offset: i32a(0), aux: Some(i32a(0)), global_ptr_ty, lds_ptr_ty, ..Default::default() });
        } else {
            cr.replace_by(op, rocdl::LoadToLDSOp { global_ptr: src, lds_ptr: dst, size: i32a(width), offset: i32a(0), aux: Some(i32a(0)), global_ptr_ty, lds_ptr_ty, ..Default::default() });
        }
        true
    }
}
