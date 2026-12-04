use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::AtomicU32;
use mlirformat::{vector, vector_hand};

use crate::patterns;
use mlirformat::{Attribute, Dim, FloatKind, Shaped, ShapedKind, Type};

use crate::{LlvmGep as Gep, MemrefToLlvm as M};
use mlirformat::{arith, llvm};
type Cr<'r, 'a, 'p> = crate::ConversionRewriter<'r, 'a, 'p>;
use crate::{LlvmOptions, MemrefLayout, OpId, ValueId};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;

pub struct VectorToLlvm;

/// Which of the vector memory ops [`VectorToLlvm::load_store`] lowers
#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Load,
    Store,
    MaskedLoad,
    MaskedStore,
}

/// A `BoolAttr` property that is set
fn flag(a: &Option<Attribute<'_>>) -> bool {
    matches!(a, Some(Attribute::Bool(true) | Attribute::Unit))
}

#[derive(Clone, Copy)]
pub struct VectorOptions<'c> {
    pub llvm: LlvmOptions,
    pub reassociate_fp_reductions: bool,
    pub force_32bit_indices: bool,
    pub use_vector_alignment: bool,
    pub gep_inbounds_nuw: bool,
    pub counter: &'c AtomicU32,
}

#[patterns(converter, options = VectorOptions<'p>)]
impl VectorToLlvm {
    fn vector<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(s),
            _ => None,
        }
    }

    fn vrank(s: &Shaped<'_>) -> usize {
        s.shape.as_ref().map_or(0, Vec::len)
    }

    fn scalable(s: &Shaped<'_>) -> bool {
        s.shape.iter().flatten().any(|d| matches!(d, Dim::Scalable(_)))
    }

    fn dim(d: &Dim) -> i64 {
        match d {
            Dim::Static(n) | Dim::Scalable(n) => *n,
            Dim::Dynamic => Dim::DYNAMIC,
        }
    }

    fn result_type<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Type<'a> {
        cr.rw.body[cr.rw.body[op].results[0]].ty.clone()
    }

    fn operand_type<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, i: usize) -> Type<'a> {
        cr.rw.body[cr.rw.body[op].operands()[i]].ty.clone()
    }

    fn convert<'a>(cr: &Cr<'_, 'a, '_>, t: &Type<'a>) -> Option<Type<'a>> {
        cr.type_converter()?.convert(t)
    }

    fn i_const<'a>(cr: &mut Cr<'_, 'a, '_>, v: i64, attr_ty: Type<'a>, ty: Type<'a>) -> ValueId {
        cr.llvm_constant(Attribute::Int { lit: format!("{v}").into(), ty: Some(attr_ty) }, ty)
    }

    fn idx_const<'a>(cr: &mut Cr<'_, 'a, '_>, opts: LlvmOptions, v: i64) -> ValueId {
        Self::i_const(cr, v, Type::Index, opts.index())
    }

    fn insert_one<'a>(cr: &mut Cr<'_, 'a, '_>, opts: LlvmOptions, agg: ValueId, v: ValueId, ty: Type<'a>, rank: usize, pos: i64) -> ValueId {
        if rank == 1 {
            let c = Self::idx_const(cr, opts, pos);
            return cr.emit(llvm::InsertElementOp { vector: agg, value: v, position: c, value_ty: cr.ty(v), position_ty: cr.ty(c), res: ty, ..Default::default() });
        }
        cr.insert_value(agg, v, &[pos])
    }

    fn extract_one<'a>(cr: &mut Cr<'_, 'a, '_>, opts: LlvmOptions, v: ValueId, ty: Type<'a>, rank: usize, pos: i64) -> ValueId {
        if rank <= 1 {
            let c = Self::idx_const(cr, opts, pos);
            return cr.emit(llvm::ExtractElementOp { vector: v, position: c, vector_ty: cr.ty(v), position_ty: cr.ty(c), res: ty, ..Default::default() });
        }
        cr.extract(v, &[pos])
    }

    fn preferred_alignment(opts: LlvmOptions, t: &Type<'_>) -> Option<i64> {
        if let Ok(LlvmType::Ptr(_)) = LlvmType::try_from(t) {
            return Some(8);
        }
        Some(match t {
            Type::Index => i64::from(opts.index_bitwidth.div_ceil(8)).max(1),
            Type::Integer { width, .. } => match *width {
                0..=8 => 1,
                9..=16 => 2,
                17..=32 => 4,
                33..=64 => 8,
                _ => 16,
            },
            Type::Float(k) => match k {
                FloatKind::F16 | FloatKind::BF16 => 2,
                FloatKind::F32 => 4,
                FloatKind::F64 => 8,
                _ => 16,
            },
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                let n: i64 = s.shape.iter().flatten().map(Self::dim).product();
                let bits = i64::from(s.elem.bit_width()?) * n;
                (((bits + 7) / 8).max(1) as u64).next_power_of_two() as i64
            }
            _ => return None,
        })
    }

    fn alignment<'a>(cr: &Cr<'_, 'a, '_>, o: VectorOptions<'_>, given: Option<&Attribute<'a>>, vector: &Type<'a>, memref: &Shaped<'a>) -> Option<i64> {
        if let Some(a) = given.and_then(M::int).filter(|a| *a != 0) {
            return Some(a);
        }
        if o.use_vector_alignment {
            let c = Self::convert(cr, vector)?;
            Self::preferred_alignment(o.llvm, &c)
        } else {
            let c = Self::convert(cr, &memref.elem)?;
            Self::preferred_alignment(o.llvm, &c)
        }
    }

    fn memref_supported(opts: LlvmOptions, s: &Shaped<'_>) -> bool {
        opts.address_space(s).is_some() && s.strides_and_offset().is_some_and(|(st, _)| st.last().is_none_or(|l| *l == 1))
    }

    #[convert(vector::BitCastOp)]
    fn bitcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::BitCastOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        if Self::vector(&rt).is_none_or(|s| Self::vrank(s) > 1) {
            return false;
        }
        let Some(t) = Self::convert(cr, &rt) else { return false };
        cr.replace_by(op, llvm::BitcastOp { arg: operands[0][0], arg_ty: cr.ty(operands[0][0]), res: t, ..Default::default() });
        true
    }

    #[convert(vector::LoadOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, load: vector::LoadOp<'a>) -> bool {
        Self::load_store(cr, op, operands, o, Access::Load, load.alignment.as_ref(), flag(&load.nontemporal))
    }

    #[convert(vector::StoreOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, store: vector::StoreOp<'a>) -> bool {
        Self::load_store(cr, op, operands, o, Access::Store, store.alignment.as_ref(), flag(&store.nontemporal))
    }

    #[convert(vector::MaskedLoadOp)]
    fn masked_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, load: vector::MaskedLoadOp<'a>) -> bool {
        Self::load_store(cr, op, operands, o, Access::MaskedLoad, load.alignment.as_ref(), false)
    }

    #[convert(vector::MaskedStoreOp)]
    fn masked_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, store: vector::MaskedStoreOp<'a>) -> bool {
        Self::load_store(cr, op, operands, o, Access::MaskedStore, store.alignment.as_ref(), false)
    }

    fn load_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, access: Access, given: Option<&Attribute<'a>>, nontemporal: bool) -> bool {
        let base_at = usize::from(access == Access::Store);
        let Some(m) = M::operand_memref(cr, op, base_at) else { return false };
        let vt = match access {
            Access::Store => Self::operand_type(cr, op, 0),
            Access::MaskedStore => Self::operand_type(cr, op, operands.len() - 1),
            Access::Load | Access::MaskedLoad => Self::result_type(cr, op),
        };
        let Some(vs) = Self::vector(&vt) else { return false };
        if Self::vrank(vs) > 1 {
            return false;
        }
        let Some(align) = Self::alignment(cr, o, given, &vt, &m) else { return false };
        let Some(lt) = Self::convert(cr, &vt) else { return false };
        let rank = M::rank(&m);
        let indices: Vec<ValueId> = operands[base_at + 1..base_at + 1 + rank].iter().flatten().copied().collect();
        let plain = matches!(access, Access::Load | Access::Store);
        let flags = if plain && o.gep_inbounds_nuw { M::NO_WRAP } else { 0 };
        let Some(ptr) = M::strided_ptr(cr, o.llvm, &m, operands[base_at][0], &indices, flags) else { return false };
        let rest: Vec<ValueId> = operands[base_at + 1 + rank..].iter().flatten().copied().collect();
        let alignment = (align != 0).then(|| Attribute::i64(align));
        match access {
            Access::Load => {
                cr.replace_by(op, llvm::LoadOp { addr: ptr, alignment, nontemporal, addr_ty: cr.ty(ptr), res: lt, ..Default::default() });
            }
            Access::Store => {
                let value = operands[0][0];
                cr.replace_by(op, llvm::StoreOp { value, addr: ptr, alignment, nontemporal, value_ty: cr.ty(value), addr_ty: cr.ty(ptr), ..Default::default() });
            }
            Access::MaskedLoad => {
                cr.replace_by(op, llvm::MaskedLoadOp { data: ptr, mask: rest[0], pass_thru: alloc::vec![rest[1]], alignment: Attribute::i32(align), data_ty: cr.ty(ptr), mask_ty: cr.ty(rest[0]), pass_thru_ty: alloc::vec![cr.ty(rest[1])], res: lt, ..Default::default() });
            }
            Access::MaskedStore => {
                cr.replace_by(op, llvm::MaskedStoreOp { value: rest[1], data: ptr, mask: rest[0], alignment: Attribute::i32(align), value_ty: cr.ty(rest[1]), data_ty: cr.ty(ptr), mask_ty: cr.ty(rest[0]), ..Default::default() });
            }
        }
        true
    }

    fn indexed_ptrs<'a>(cr: &mut Cr<'_, 'a, '_>, o: VectorOptions<'_>, m: &Shaped<'a>, vs: &Shaped<'a>, base: ValueId, index: ValueId) -> Option<ValueId> {
        let d = vs.shape.as_ref()?.first()?.clone();
        let ptrs = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![d]), elem: Type::from(LlvmType::Ptr(o.llvm.address_space(m)?)).into(), extras: Vec::new() }));
        let elem = M::elem(cr, &m.elem)?;
        Some(M::gep(cr, ptrs, elem, base, &[Gep::V(index)], 0))
    }

    #[convert(vector::GatherOp)]
    fn gather<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, gather: vector::GatherOp<'a>) -> bool {
        Self::gather_scatter(cr, op, operands, o, false, gather.alignment.as_ref())
    }

    #[convert(vector::ScatterOp)]
    fn scatter<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, scatter: vector::ScatterOp<'a>) -> bool {
        Self::gather_scatter(cr, op, operands, o, true, scatter.alignment.as_ref())
    }

    fn gather_scatter<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, scatter: bool, given: Option<&Attribute<'a>>) -> bool {
        let Some(m) = M::operand_memref(cr, op, 0) else { return false };
        if !Self::memref_supported(o.llvm, &m) {
            return false;
        }
        let vt = if scatter { Self::operand_type(cr, op, operands.len() - 1) } else { Self::result_type(cr, op) };
        let Some(vs) = Self::vector(&vt).cloned() else { return false };
        if Self::vrank(&vs) > 1 {
            return false;
        }
        let Some(align) = Self::alignment(cr, o, given, &vt, &m) else { return false };
        let rank = M::rank(&m);
        let offsets: Vec<ValueId> = operands[1..1 + rank].iter().flatten().copied().collect();
        let Some(ptr) = M::strided_ptr(cr, o.llvm, &m, operands[0][0], &offsets, 0) else { return false };
        let rest: Vec<ValueId> = operands[1 + rank..].iter().flatten().copied().collect();
        let Some(ptrs) = Self::indexed_ptrs(cr, o, &m, &vs, ptr, rest[0]) else { return false };
        if scatter {
            cr.replace_by(op, llvm::masked_scatter { value: rest[2], ptrs, mask: rest[1], alignment: Attribute::i32(align), value_ty: cr.ty(rest[2]), ptrs_ty: cr.ty(ptrs), mask_ty: cr.ty(rest[1]), ..Default::default() });
        } else {
            let Some(lt) = Self::convert(cr, &vt) else { return false };
            cr.replace_by(op, llvm::masked_gather { ptrs, mask: rest[1], pass_thru: alloc::vec![rest[2]], alignment: Attribute::i32(align), ptrs_ty: cr.ty(ptrs), mask_ty: cr.ty(rest[1]), pass_thru_ty: alloc::vec![cr.ty(rest[2])], res: lt, ..Default::default() });
        }
        true
    }

    #[convert(vector::ExpandLoadOp)]
    fn expand_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, load: vector::ExpandLoadOp<'a>) -> bool {
        Self::expand_compress(cr, op, operands, o, false, load.alignment.as_ref())
    }

    #[convert(vector::CompressStoreOp)]
    fn compress_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, store: vector::CompressStoreOp<'a>) -> bool {
        Self::expand_compress(cr, op, operands, o, true, store.alignment.as_ref())
    }

    fn expand_compress<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, compress: bool, given: Option<&Attribute<'a>>) -> bool {
        let Some(m) = M::operand_memref(cr, op, 0) else { return false };
        let rank = M::rank(&m);
        let indices: Vec<ValueId> = operands[1..1 + rank].iter().flatten().copied().collect();
        let Some(ptr) = M::strided_ptr(cr, o.llvm, &m, operands[0][0], &indices, 0) else { return false };
        let rest: Vec<ValueId> = operands[1 + rank..].iter().flatten().copied().collect();
        let align = given.and_then(M::int).unwrap_or(1);
        // The pointer's alignment, as its argument attribute (the pointer is argument `at`)
        let arg_attrs = |at: usize| {
            (align != 1).then(|| {
                let mut dicts = vec![Attribute::Dict(Vec::new()); 3];
                dicts[at] = Attribute::Dict(vec![mlirformat::NamedAttr { name: "llvm.align".into(), value: Some(Attribute::i64(align)) }]);
                Attribute::Array(dicts)
            })
        };
        if compress {
            let (value, mask) = (rest[1], rest[0]);
            cr.replace_by(op, llvm::masked_compressstore { value, ptr, mask, arg_attrs: arg_attrs(1), value_ty: cr.ty(value), ptr_ty: cr.ty(ptr), mask_ty: cr.ty(mask), ..Default::default() });
        } else {
            let rt = Self::result_type(cr, op);
            let Some(lt) = Self::convert(cr, &rt) else { return false };
            let (mask, passthru) = (rest[0], rest[1]);
            cr.replace_by(op, llvm::masked_expandload { ptr, mask, passthru, arg_attrs: arg_attrs(0), ptr_ty: cr.ty(ptr), mask_ty: cr.ty(mask), passthru_ty: cr.ty(passthru), res: lt, ..Default::default() });
        }
        true
    }

    fn kind(kind: &Attribute<'_>) -> Option<String> {
        match kind {
            Attribute::Extended { ext, .. } => Some(String::from(ext.inner()?)),
            _ => None,
        }
    }

    fn fmf<'a>(fastmath: Option<&Attribute<'a>>, reassoc: bool) -> Attribute<'a> {
        let a = crate::llvm_fastmath(fastmath);
        if !reassoc {
            return a;
        }
        let mut flags: Vec<&str> = a.inner().unwrap_or("none").split(',').map(str::trim).filter(|f| !f.is_empty() && *f != "none").collect();
        if !flags.contains(&"reassoc") {
            flags.push("reassoc");
        }
        let order = ["nnan", "ninf", "nsz", "arcp", "contract", "afn", "reassoc"];
        flags.sort_by_key(|f| order.iter().position(|o| o == f));
        let text = if flags.len() == 7 { String::from("fast") } else { flags.join(", ") };
        Attribute::dialect_with("llvm.fastmath", text)
    }

    fn neutral<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, what: &str) -> ValueId {
        let w = ty.bit_width().unwrap_or(64);
        let value = match what {
            "zero" if matches!(ty, Type::Float(_)) => Attribute::Float { lit: "0.000000e+00".into(), ty: Some(ty.clone()) },
            "zero" => Attribute::Int { lit: "0".into(), ty: Some(ty.clone()) },
            "fpone" => Attribute::Float { lit: "1.000000e+00".into(), ty: Some(ty.clone()) },
            "intone" => Attribute::Int { lit: "1".into(), ty: Some(ty.clone()) },
            "allones" | "uintmax" => Attribute::Int { lit: "-1".into(), ty: Some(ty.clone()) },
            "sintmin" => Attribute::Int { lit: format!("{}", -(1i128 << (w - 1))).into(), ty: Some(ty.clone()) },
            "sintmax" => Attribute::Int { lit: format!("{}", (1i128 << (w - 1)) - 1).into(), ty: Some(ty.clone()) },
            "uintmin" => Attribute::Int { lit: "0".into(), ty: Some(ty.clone()) },
            n => {
                let neg = n == "fpmax";
                let hex = match w {
                    16 if matches!(ty, Type::Float(FloatKind::BF16)) => if neg { "0xFFC0" } else { "0x7FC0" },
                    16 => if neg { "0xFE00" } else { "0x7E00" },
                    32 => if neg { "0xFFC00000" } else { "0x7FC00000" },
                    _ => if neg { "0xFFF8000000000000" } else { "0x7FF8000000000000" },
                };
                Attribute::Float { lit: hex.into(), ty: Some(ty.clone()) }
            }
        };
        cr.llvm_constant(value, ty.clone())
    }

    #[convert(vector::ReductionOp)]
    fn reduction<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, reduction: vector::ReductionOp<'a>) -> bool {
        let Some(kind) = Self::kind(&reduction.kind) else { return false };
        let elt = Self::result_type(cr, op);
        let Some(lt) = Self::convert(cr, &elt) else { return false };
        let v = operands[0][0];
        let acc = operands.get(1).map(|a| a[0]);
        let int = matches!(elt, Type::Index | Type::Integer { .. });
        let none = crate::LlvmAttrs::default();
        let result = if int {
            let (intr, scalar, pred) = match &*kind {
                "add" => (crate::map_target!(llvm::vector_reduce_add), Some(crate::map_target!(llvm::AddOp)), None),
                "mul" => (crate::map_target!(llvm::vector_reduce_mul), Some(crate::map_target!(llvm::MulOp)), None),
                "minui" => (crate::map_target!(llvm::vector_reduce_umin), None, Some(7)),
                "minsi" => (crate::map_target!(llvm::vector_reduce_smin), None, Some(3)),
                "maxui" => (crate::map_target!(llvm::vector_reduce_umax), None, Some(9)),
                "maxsi" => (crate::map_target!(llvm::vector_reduce_smax), None, Some(5)),
                "and" => (crate::map_target!(llvm::vector_reduce_and), Some(crate::map_target!(llvm::AndOp)), None),
                "or" => (crate::map_target!(llvm::vector_reduce_or), Some(crate::map_target!(llvm::OrOp)), None),
                "xor" => (crate::map_target!(llvm::vector_reduce_xor), Some(crate::map_target!(llvm::XOrOp)), None),
                _ => return false,
            };
            let r = cr.llvm_op(intr, &[v], lt.clone(), &none);
            match (acc, scalar, pred) {
                (Some(a), Some(s), _) => cr.llvm_op(s, &[a, r], lt.clone(), &none),
                (Some(a), None, Some(p)) => {
                    let c = cr.emit(llvm::ICmpOp { lhs: a, rhs: r, predicate: llvm::ICmpPredicate::try_from((p) as i64).expect("case"), lhs_ty: cr.ty(a), res: Type::int(1), ..Default::default() });
                    cr.emit(llvm::SelectOp { condition: c, true_value: a, false_value: r, condition_ty: cr.ty(c), res: lt.clone(), ..Default::default() })
                }
                _ => r,
            }
        } else {
            if !matches!(elt, Type::Float(_)) {
                return false;
            }
            let fmf = Self::fmf(reduction.fastmath.as_ref(), o.reassociate_fp_reductions);
            match &*kind {
                "add" | "mul" => {
                    let a = match acc {
                        Some(a) => a,
                        None => Self::neutral(cr, &lt, if kind == "add" { "zero" } else { "fpone" }),
                    };
                    let to = if kind == "add" { crate::map_target!(llvm::vector_reduce_fadd) } else { crate::map_target!(llvm::vector_reduce_fmul) };
                    cr.llvm_op(to, &[a, v], lt.clone(), &crate::LlvmAttrs { fastmath: Some(fmf), ..Default::default() })
                }
                k @ ("minimumf" | "maximumf" | "minnumf" | "maxnumf") => {
                    let (intr, scalar) = match k {
                        "minimumf" => (crate::map_target!(llvm::vector_reduce_fminimum), crate::map_target!(llvm::MinimumOp)),
                        "maximumf" => (crate::map_target!(llvm::vector_reduce_fmaximum), crate::map_target!(llvm::MaximumOp)),
                        "minnumf" => (crate::map_target!(llvm::vector_reduce_fmin), crate::map_target!(llvm::MinNumOp)),
                        _ => (crate::map_target!(llvm::vector_reduce_fmax), crate::map_target!(llvm::MaxNumOp)),
                    };
                    let r = cr.llvm_op(intr, &[v], lt.clone(), &crate::LlvmAttrs { fastmath: Some(fmf), ..Default::default() });
                    match acc {
                        Some(a) => cr.llvm_op(scalar, &[r, a], lt.clone(), &none),
                        None => r,
                    }
                }
                _ => return false,
            }
        };
        cr.replace(op, vec![vec![result]]);
        true
    }

    #[convert(vector::MaskOp)]
    fn masked_reduction<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::MaskOp<'a>) -> bool {
        let region = cr.rw.body[op].regions()[0];
        let Some(&block) = cr.rw.body[region].blocks.first() else { return false };
        let Some(red) = cr.rw.body.first_op(block) else { return false };
        let Some(reduction) = cr.rw.body[red].typed::<vector::ReductionOp>().cloned() else { return false };
        let Some(kind) = Self::kind(&reduction.kind) else { return false };
        let elt = Self::result_type(cr, red);
        let Some(lt) = Self::convert(cr, &elt) else { return false };
        let v = cr.rw.body[red].operands()[0];
        let acc = cr.rw.body[red].operands().get(1).copied();
        let mask = operands[0][0];
        let fmf = crate::llvm_fastmath(reduction.fastmath.as_ref());
        let int = matches!(elt, Type::Index | Type::Integer { .. });
        let vp = |cr: &mut Cr<'_, 'a, '_>, to: crate::LlvmTarget<'a>, neutral: &str| -> ValueId {
            let a = match acc {
                Some(a) => a,
                None => Self::neutral(cr, &lt, neutral),
            };
            let vt = cr.rw.body[v].ty.clone();
            let n = Self::vector(&vt).and_then(|s| s.shape.as_ref()?.first().cloned()).unwrap_or(Dim::Static(1));
            let base = Self::i_const(cr, Self::dim(&n), Type::int(32), Type::int(32));
            let len = if matches!(n, Dim::Scalable(_)) {
                let vscale = cr.emit(vector::VectorScaleOp { res: Type::Index, ..Default::default() });
                let cast = cr.emit(arith::IndexCast { input: vscale, in_ty: cr.ty(vscale), out: Type::int(32), ..Default::default() });
                cr.emit(arith::MulI { lhs: base, rhs: cast, result: Type::int(32), ..Default::default() })
            } else {
                base
            };
            cr.llvm_op(to, &[a, v, mask, len], lt.clone(), &crate::LlvmAttrs::default())
        };
        let result = match (&*kind, int) {
            ("add", true) => vp(cr, crate::map_target!(llvm::VPReduceAddOp), "zero"),
            ("add", false) => vp(cr, crate::map_target!(llvm::VPReduceFAddOp), "zero"),
            ("mul", true) => vp(cr, crate::map_target!(llvm::VPReduceMulOp), "intone"),
            ("mul", false) => vp(cr, crate::map_target!(llvm::VPReduceFMulOp), "fpone"),
            ("minui", _) => vp(cr, crate::map_target!(llvm::VPReduceUMinOp), "uintmax"),
            ("minsi", _) => vp(cr, crate::map_target!(llvm::VPReduceSMinOp), "sintmax"),
            ("maxui", _) => vp(cr, crate::map_target!(llvm::VPReduceUMaxOp), "uintmin"),
            ("maxsi", _) => vp(cr, crate::map_target!(llvm::VPReduceSMaxOp), "sintmin"),
            ("and", _) => vp(cr, crate::map_target!(llvm::VPReduceAndOp), "allones"),
            ("or", _) => vp(cr, crate::map_target!(llvm::VPReduceOrOp), "zero"),
            ("xor", _) => vp(cr, crate::map_target!(llvm::VPReduceXorOp), "zero"),
            ("minnumf", _) => vp(cr, crate::map_target!(llvm::VPReduceFMinOp), "fpmax"),
            ("maxnumf", _) => vp(cr, crate::map_target!(llvm::VPReduceFMaxOp), "fpmin"),
            (k @ ("maximumf" | "minimumf"), _) => {
                let vt = cr.rw.body[v].ty.clone();
                let (bits, lit) = match (k, lt.bit_width()) {
                    ("maximumf", Some(16)) => (16, "-5.960460e-08"),
                    ("maximumf", Some(64)) => (64, "-4.940660e-324"),
                    ("maximumf", _) => (32, "-1.401300e-45"),
                    (_, Some(16)) => (16, "6.550400e+04"),
                    (_, Some(64)) => (64, "1.7976931348623157E+308"),
                    _ => (32, "3.40282347E+38"),
                };
                let _ = bits;
                let dense = Attribute::Builtin { name: "dense".into(), body: format!("<{lit}>").into(), ty: Some(vt.clone()) };
                let neutral = cr.llvm_constant(dense, vt.clone());
                let sel = cr.emit(llvm::SelectOp { condition: mask, true_value: v, false_value: neutral, condition_ty: cr.ty(mask), res: vt, ..Default::default() });
                let (intr, scalar) = if k == "maximumf" {
                    (crate::map_target!(llvm::vector_reduce_fmaximum), crate::map_target!(llvm::MaximumOp))
                } else {
                    (crate::map_target!(llvm::vector_reduce_fminimum), crate::map_target!(llvm::MinimumOp))
                };
                let r = cr.llvm_op(intr, &[sel], lt.clone(), &crate::LlvmAttrs { fastmath: Some(fmf), ..Default::default() });
                match acc {
                    Some(a) => cr.llvm_op(scalar, &[r, a], lt.clone(), &crate::LlvmAttrs::default()),
                    None => r,
                }
            }
            _ => return false,
        };
        let _ = o;
        cr.replace(op, vec![vec![result]]);
        true
    }

    #[convert(vector_hand::Shuffle)]
    fn shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector_hand::Shuffle<'a>) -> bool {
        let (t1, t2, rt) = (Self::operand_type(cr, op, 0), Self::operand_type(cr, op, 1), Self::result_type(cr, op));
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        let mask = cr.rw.body.dense_i64(op, "mask");
        let rank = Self::vector(&rt).map_or(0, Self::vrank);
        let (v1, v2) = (operands[0][0], operands[1][0]);
        if rank <= 1 && t1 == t2 {
            cr.replace_by(op, llvm::ShuffleVectorOp { v1, v2, mask: Attribute::dense_i32(&mask), v1_ty: cr.ty(v1), res: lt, ..Default::default() });
            return true;
        }
        let v1_dim = Self::vector(&t1).and_then(|s| s.shape.as_ref()?.first().map(Self::dim)).unwrap_or(1);
        let elt = match LlvmType::try_from(&lt) {
            Ok(LlvmType::Array(_, e)) => *e,
            _ => match Self::vector(&lt) {
                Some(s) => (*s.elem).clone(),
                None => return false,
            },
        };
        let mut ins = cr.poison(lt.clone());
        for (pos, &e) in mask.iter().enumerate() {
            let (value, e) = if e >= v1_dim { (v2, e - v1_dim) } else { (v1, e) };
            let x = Self::extract_one(cr, o.llvm, value, elt.clone(), rank, e);
            ins = Self::insert_one(cr, o.llvm, ins, x, lt.clone(), rank, pos as i64);
        }
        cr.replace(op, vec![vec![ins]]);
        true
    }

    fn positions<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, dynamic: &[ValueId]) -> Vec<Result<i64, ValueId>> {
        let mut d = dynamic.iter();
        cr.rw.body.dense_i64(op, "static_position").into_iter().map(|p| if p == Dim::DYNAMIC { Err(*d.next().expect("dynamic position")) } else { Ok(p) }).collect()
    }

    fn position_value<'a>(cr: &mut Cr<'_, 'a, '_>, p: Result<i64, ValueId>) -> ValueId {
        match p {
            Ok(c) => Self::i_const(cr, c, Type::int(64), Type::int(64)),
            Err(v) => v,
        }
    }

    #[convert(vector::ExtractOp)]
    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::ExtractOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        if Self::convert(cr, &rt).is_none() {
            return false;
        }
        let st = Self::operand_type(cr, op, 0);
        let src_rank = Self::vector(&st).map_or(0, Self::vrank);
        let dynamic: Vec<ValueId> = operands[1..].iter().flatten().copied().collect();
        let mut pos = Self::positions(cr, op, &dynamic);
        let aggregate = src_rank >= 2;
        let scalar = pos.len() == src_rank;
        if src_rank == 0 {
            pos.push(Ok(0));
        }
        let mut x = operands[0][0];
        if aggregate {
            let p = if scalar { &pos[..pos.len() - 1] } else { &pos[..] };
            let Some(consts) = p.iter().map(|r| r.ok()).collect::<Option<Vec<i64>>>() else { return false };
            x = cr.extract(x, &consts);
        }
        if scalar {
            let last = *pos.last().expect("position");
            let idx = Self::position_value(cr, last);
            let et = match Self::vector(&cr.rw.body[x].ty.clone()) {
                Some(s) => (*s.elem).clone(),
                None => return false,
            };
            x = cr.emit(llvm::ExtractElementOp { vector: x, position: idx, vector_ty: cr.ty(x), position_ty: cr.ty(idx), res: et, ..Default::default() });
        }
        let _ = o;
        cr.replace(op, vec![vec![x]]);
        true
    }

    #[convert(vector::InsertOp)]
    fn insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::InsertOp<'a>) -> bool {
        let dt = Self::operand_type(cr, op, 1);
        let Some(lt) = Self::convert(cr, &dt) else { return false };
        let rank = Self::vector(&dt).map_or(0, Self::vrank);
        let dynamic: Vec<ValueId> = operands[2..].iter().flatten().copied().collect();
        let pos = Self::positions(cr, op, &dynamic);
        let nested = matches!(LlvmType::try_from(&lt), Ok(LlvmType::Array(..)));
        let innermost = pos.len() == rank;
        let outer = if innermost { &pos[..pos.len().saturating_sub(1)] } else { &pos[..] };
        let scalar_pos = if rank == 0 { Some(Ok(0)) } else if innermost { pos.last().copied() } else { None };
        let (value, dest) = (operands[0][0], operands[1][0]);
        let mut agg = value;
        if innermost {
            if nested {
                let Some(consts) = outer.iter().map(|r| r.ok()).collect::<Option<Vec<i64>>>() else { return false };
                agg = cr.extract(dest, &consts);
            } else {
                agg = dest;
            }
            let idx = Self::position_value(cr, scalar_pos.expect("innermost"));
            let ty = cr.rw.body[agg].ty.clone();
            agg = cr.emit(llvm::InsertElementOp { vector: agg, value, position: idx, value_ty: cr.ty(value), position_ty: cr.ty(idx), res: ty, ..Default::default() });
        }
        let mut result = agg;
        if nested {
            let Some(consts) = outer.iter().map(|r| r.ok()).collect::<Option<Vec<i64>>>() else { return false };
            result = cr.insert_value(dest, agg, &consts);
        }
        cr.replace(op, vec![vec![result]]);
        true
    }

    #[convert(vector::FMAOp)]
    fn fma<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::FMAOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        if Self::vector(&rt).is_none_or(|s| Self::vrank(s) > 1) {
            return false;
        }
        let ty = cr.rw.body[operands[0][0]].ty.clone();
        cr.replace_by(op, llvm::FMulAddOp { a: operands[0][0], b: operands[1][0], c: operands[2][0], res: ty, ..Default::default() });
        true
    }

    #[convert(vector::ScalableInsertOp)]
    fn scalable_insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, insert: vector::ScalableInsertOp<'a>) -> bool {
        let Some(pos) = M::int(&insert.pos) else { return false };
        let ty = cr.rw.body[operands[1][0]].ty.clone();
        cr.replace_by(op, llvm::vector_insert { dstvec: operands[1][0], srcvec: operands[0][0], pos: Attribute::i64(pos), srcvec_ty: cr.ty(operands[0][0]), res: ty, ..Default::default() });
        true
    }

    #[convert(vector::ScalableExtractOp)]
    fn scalable_extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, extract: vector::ScalableExtractOp<'a>) -> bool {
        let Some(pos) = M::int(&extract.pos) else { return false };
        let rt = Self::result_type(cr, op);
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        cr.replace_by(op, llvm::vector_extract { srcvec: operands[0][0], pos: Attribute::i64(pos), srcvec_ty: cr.ty(operands[0][0]), res: lt, ..Default::default() });
        true
    }

    fn contiguous_strides(s: &Shaped<'_>) -> Option<Vec<i64>> {
        let (strides, _) = s.strides_and_offset()?;
        if strides.last().is_some_and(|l| *l != 1) {
            return None;
        }
        if s.identity_layout() {
            return Some(strides);
        }
        let sizes = s.dims().unwrap_or_default();
        for i in 0..strides.len().saturating_sub(1) {
            if sizes[i + 1] == Dim::DYNAMIC || strides[i] == Dim::DYNAMIC || strides[i + 1] == Dim::DYNAMIC || strides[i] != strides[i + 1] * sizes[i + 1] {
                return None;
            }
        }
        Some(strides)
    }

    #[convert(vector::TypeCastOp)]
    fn type_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::TypeCastOp<'a>) -> bool {
        let (Some(src), Some(dst)) = (M::operand_memref(cr, op, 0), M::result_memref(cr, op)) else { return false };
        if src.dims().unwrap_or_default().contains(&Dim::DYNAMIC) || dst.dims().unwrap_or_default().contains(&Dim::DYNAMIC) || src.shape.is_none() || dst.shape.is_none() {
            return false;
        }
        let desc = operands[0][0];
        if !matches!(LlvmType::try_from(&cr.rw.body[desc].ty), Ok(LlvmType::Struct { .. })) {
            return false;
        }
        let Some(ty) = crate::LlvmConverter::convert_memref(o.llvm, &dst) else { return false };
        if Self::contiguous_strides(&src).is_none() {
            return false;
        }
        let Some(ts) = Self::contiguous_strides(&dst) else { return false };
        if ts.contains(&Dim::DYNAMIC) {
            return false;
        }
        let i64t = Type::int(64);
        let mut d = cr.poison(ty);
        let a = cr.extract(desc, &[0]);
        d = cr.insert_value(d, a, &[0]);
        let p = cr.extract(desc, &[1]);
        d = cr.insert_value(d, p, &[1]);
        let z = Self::i_const(cr, 0, Type::Index, i64t.clone());
        d = cr.insert_value(d, z, &[2]);
        for (i, size) in dst.dims().unwrap_or_default().into_iter().enumerate() {
            let s = Self::i_const(cr, size, Type::Index, i64t.clone());
            d = cr.insert_value(d, s, &[3, i as i64]);
            let st = Self::i_const(cr, ts[i], Type::Index, i64t.clone());
            d = cr.insert_value(d, st, &[4, i as i64]);
        }
        cr.replace(op, vec![vec![d]]);
        true
    }

    #[convert(vector::CreateMaskOp, untyped)]
    fn create_mask<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::CreateMaskOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        let Some(s) = Self::vector(&rt).cloned() else { return false };
        if Self::vrank(&s) != 1 || !Self::scalable(&s) {
            return false;
        }
        let it = Type::int(if o.force_32bit_indices { 32 } else { 64 });
        let d = s.shape.as_ref().expect("rank 1")[0].clone();
        let vt = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![d]), elem: it.clone().into(), extras: Vec::new() }));
        let indices = cr.emit(llvm::StepVectorOp { res: vt.clone(), ..Default::default() });
        let bound = operands[0][0];
        let bound = if o.force_32bit_indices {
            let max = cr.emit(arith::Constant { value: Attribute::index((i32::MAX).into()), result: Type::Index, ..Default::default() });
            let bt = cr.rw.body[bound].ty.clone();
            cr.emit(arith::MinSI { lhs: bound, rhs: max, result: bt, ..Default::default() })
        } else {
            bound
        };
        let bt = cr.rw.body[bound].ty.clone();
        let bound = match (bt.bit_width(), &bt) {
            (_, Type::Index) => cr.emit(arith::IndexCast { input: bound, in_ty: cr.ty(bound), out: it.clone(), ..Default::default() }),
            (Some(w), _) if w > it.bit_width().unwrap_or(64) => cr.emit(arith::TruncI { input: bound, in_ty: cr.ty(bound), out: it.clone(), ..Default::default() }),
            (Some(w), _) if w < it.bit_width().unwrap_or(64) => cr.emit(arith::ExtSI { input: bound, in_ty: cr.ty(bound), out: it.clone(), ..Default::default() }),
            _ => bound,
        };
        let bounds = cr.emit(vector::BroadcastOp { source: bound, source_ty: cr.ty(bound), vector: vt, ..Default::default() });
        let mt = Type::Shaped(alloc::boxed::Box::new(Shaped { elem: Type::int(1).into(), ..s.clone() }));
        let c = cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((2) as i64).expect("case"), lhs: indices, rhs: bounds, ty: cr.ty(indices), result: mt, ..Default::default() });
        cr.replace(op, vec![vec![c]]);
        true
    }

    fn call_void<'a>(cr: &mut Cr<'_, 'a, '_>, module: OpId, name: &str, args: &[ValueId], params: Vec<Type<'_>>) -> Option<()> {
        let params: Vec<Type> = params.into_iter().map(|t| Type::owned(&t)).collect();
        cr.llvm_func(module, name, params, LlvmType::void(), false)?;
        cr.llvm_call(name, args, &[]);
        Some(())
    }

    #[convert(vector::PrintOp)]
    fn print<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, print: vector::PrintOp<'a>) -> bool {
        let Some(module) = cr.module_of(op) else { return false };
        if let Some(src) = operands.first().map(|v| v[0]) {
            let pt = Self::operand_type(cr, op, 0);
            if Self::vector(&pt).is_some() {
                return false;
            }
            if Self::print_scalar(cr, module, &pt, src).is_none() {
                return false;
            }
        }
        let punct = match &print.punctuation {
            Some(Attribute::Extended { ext, .. }) => String::from(ext.inner().unwrap_or("")),
            _ => String::from("newline"),
        };
        if let Some(Attribute::Str { lit, .. }) = &print.string_literal {
            let bytes = crate::unescape(&lit);
            if cr.print_str_call(module, "vector_print_str", &bytes, "printString", o.counter).is_none() {
                return false;
            }
        } else if punct != "no_punctuation" {
            let name = match &*punct {
                "close" => "printClose",
                "open" => "printOpen",
                "comma" => "printComma",
                _ => "printNewline",
            };
            if Self::call_void(cr, module, name, &[], Vec::new()).is_none() {
                return false;
            }
        }
        cr.erase(op);
        true
    }

    fn print_scalar<'a>(cr: &mut Cr<'_, 'a, '_>, module: OpId, pt: &Type<'_>, value: ValueId) -> Option<()> {
        Self::convert(cr, &Type::owned(pt))?;
        let i64t = Type::int(64);
        // The cast to the runtime's parameter type, as (input, input type, result type) -> op
        type Cast<'a> = fn(ValueId, Type<'a>, Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;
        let bitcast: Cast<'a> = |arg, arg_ty, res| alloc::boxed::Box::new(llvm::BitcastOp { arg, arg_ty, res, ..Default::default() });
        let extui: Cast<'a> = |input, in_ty, out| alloc::boxed::Box::new(arith::ExtUI { input, in_ty, out, ..Default::default() });
        let extsi: Cast<'a> = |input, in_ty, out| alloc::boxed::Box::new(arith::ExtSI { input, in_ty, out, ..Default::default() });
        let (name, conv): (&str, Option<(Cast<'a>, Type)>) = match pt {
            Type::Float(FloatKind::F32) => ("printF32", None),
            Type::Float(FloatKind::F64) => ("printF64", None),
            Type::Float(FloatKind::F16) => ("printF16", Some((bitcast, Type::int(16)))),
            Type::Float(FloatKind::BF16) => ("printBF16", Some((bitcast, Type::int(16)))),
            Type::Index => ("printU64", None),
            Type::Integer { width, signedness } => {
                if *width > 64 {
                    return None;
                }
                if *signedness == mlirformat::Signedness::Unsigned {
                    ("printU64", (*width < 64).then(|| (extui, i64t.clone())))
                } else if *width == 1 {
                    ("printI64", Some((extui, i64t.clone())))
                } else {
                    ("printI64", (*width < 64).then(|| (extsi, i64t.clone())))
                }
            }
            _ => return None,
        };
        let param = match name {
            "printF32" => Type::Float(FloatKind::F32),
            "printF64" => Type::Float(FloatKind::F64),
            "printF16" | "printBF16" => Type::int(16),
            _ => i64t,
        };
        cr.llvm_func(module, name, vec![param], LlvmType::void(), false)?;
        let v = match conv {
            Some((cast, t)) => {
                let in_ty = cr.ty(value);
                cr.emit_box(cast(value, in_ty, t))
            }
            None => value,
        };
        cr.llvm_call(name, &[v], &[]);
        Some(())
    }

    #[convert(vector::BroadcastOp)]
    fn broadcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::BroadcastOp<'a>) -> bool {
        let st = Self::operand_type(cr, op, 0);
        if Self::vector(&st).is_some() {
            return false;
        }
        let rt = Self::result_type(cr, op);
        let Some(rs) = Self::vector(&rt).cloned() else { return false };
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        let src = operands[0][0];
        let zero_i32 = |cr: &mut Cr<'_, 'a, '_>| Self::i_const(cr, 0, Type::int(32), Type::int(32));
        let shape = rs.shape.clone().unwrap_or_default();
        if shape.len() <= 1 {
            let poison = cr.poison(lt.clone());
            let zero = zero_i32(cr);
            let v = cr.emit(llvm::InsertElementOp { vector: poison, value: src, position: zero, value_ty: cr.ty(src), position_ty: cr.ty(zero), res: lt.clone(), ..Default::default() });
            if shape.is_empty() {
                cr.replace(op, vec![vec![v]]);
                return true;
            }
            let width = Self::dim(&shape[0]);
            let r = if width == 1 { v } else { cr.emit(llvm::ShuffleVectorOp { v1: v, v2: poison, mask: Attribute::dense_i32(&vec![0; width as usize]), v1_ty: cr.ty(v), res: lt.clone(), ..Default::default() }) };
            cr.replace(op, vec![vec![r]]);
            return true;
        }
        let mut sizes = Vec::new();
        let mut t = lt.clone();
        while let Ok(LlvmType::Array(n, e)) = LlvmType::try_from(&t) {
            sizes.push(n);
            t = *e;
        }
        let one_d = t;
        let mut desc = cr.poison(lt);
        let vdesc = cr.poison(one_d.clone());
        let zero = zero_i32(cr);
        let mut v = cr.emit(llvm::InsertElementOp { vector: vdesc, value: src, position: zero, value_ty: cr.ty(src), position_ty: cr.ty(zero), res: one_d.clone(), ..Default::default() });
        let width = Self::dim(shape.last().expect("rank > 1"));
        v = cr.emit(llvm::ShuffleVectorOp { v1: v, v2: v, mask: Attribute::dense_i32(&vec![0; width as usize]), v1_ty: cr.ty(v), res: one_d, ..Default::default() });
        let mut pos = vec![0i64; sizes.len()];
        'outer: loop {
            desc = cr.insert_value(desc, v, &pos);
            for d in (0..sizes.len()).rev() {
                pos[d] += 1;
                if (pos[d] as u64) < sizes[d] {
                    continue 'outer;
                }
                pos[d] = 0;
            }
            break;
        }
        cr.replace(op, vec![vec![desc]]);
        true
    }

    #[convert(vector::InterleaveOp)]
    fn interleave<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::InterleaveOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        let Some(rs) = Self::vector(&rt).cloned() else { return false };
        if Self::vrank(&rs) != 1 {
            return false;
        }
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        let (l, r) = (operands[0][0], operands[1][0]);
        if Self::scalable(&rs) {
            cr.replace_by(op, llvm::vector_interleave2 { vec1: l, vec2: r, vec1_ty: cr.ty(l), res: lt, ..Default::default() });
            return true;
        }
        let n = Self::dim(&rs.shape.as_ref().expect("rank 1")[0]);
        let mask: Vec<i64> = (0..n / 2).flat_map(|i| [i, n / 2 + i]).collect();
        cr.replace_by(op, llvm::ShuffleVectorOp { v1: l, v2: r, mask: Attribute::dense_i32(&mask), v1_ty: cr.ty(l), res: lt, ..Default::default() });
        true
    }

    #[convert(vector::DeinterleaveOp)]
    fn deinterleave<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::DeinterleaveOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        let st = Self::operand_type(cr, op, 0);
        let Some(rs) = Self::vector(&rt).cloned() else { return false };
        if Self::vrank(&rs) != 1 {
            return false;
        }
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        let src = operands[0][0];
        if Self::scalable(&rs) {
            let packed = LlvmType::literal(vec![lt.clone(), lt]);
            let i = cr.emit(llvm::vector_deinterleave2 { vec: src, vec_ty: cr.ty(src), res: packed, ..Default::default() });
            let even = cr.extract(i, &[0]);
            let odd = cr.extract(i, &[1]);
            cr.replace(op, vec![vec![even], vec![odd]]);
            return true;
        }
        let n = Self::vector(&st).and_then(|s| s.shape.as_ref()?.first().map(Self::dim)).unwrap_or(0);
        let even: Vec<i64> = (0..n).filter(|i| i % 2 == 0).collect();
        let odd: Vec<i64> = (0..n).filter(|i| i % 2 == 1).collect();
        let poison = cr.poison(st);
        let e = cr.emit(llvm::ShuffleVectorOp { v1: src, v2: poison, mask: Attribute::dense_i32(&even), v1_ty: cr.ty(src), res: lt.clone(), ..Default::default() });
        let o = cr.emit(llvm::ShuffleVectorOp { v1: src, v2: poison, mask: Attribute::dense_i32(&odd), v1_ty: cr.ty(src), res: lt, ..Default::default() });
        cr.replace(op, vec![vec![e], vec![o]]);
        true
    }

    #[convert(vector::FromElementsOp)]
    fn from_elements<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::FromElementsOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        if Self::vector(&rt).is_none_or(|s| Self::vrank(s) > 1) {
            return false;
        }
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        let mut r = cr.poison(lt.clone());
        for (i, v) in operands.iter().flatten().enumerate() {
            let c = Self::i_const(cr, i as i64, o.llvm.index(), o.llvm.index());
            r = cr.emit(llvm::InsertElementOp { vector: r, value: *v, position: c, value_ty: cr.ty(*v), position_ty: cr.ty(c), res: lt.clone(), ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(vector::ToElementsOp)]
    fn to_elements<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::ToElementsOp<'a>) -> bool {
        let src = operands[0][0];
        let mut results = Vec::new();
        for (i, r) in cr.rw.body[op].results.clone().into_iter().enumerate() {
            if cr.rw.body[r].uses.is_empty() {
                results.push(Vec::new());
                continue;
            }
            let c = Self::i_const(cr, i as i64, o.llvm.index(), o.llvm.index());
            let rt = cr.rw.body[r].ty.clone();
            let Some(lt) = Self::convert(cr, &rt) else { return false };
            results.push(vec![cr.emit(llvm::ExtractElementOp { vector: src, position: c, vector_ty: cr.ty(src), position_ty: cr.ty(c), res: lt, ..Default::default() })]);
        }
        cr.replace(op, results);
        true
    }

    #[convert(vector::StepOp)]
    fn step<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: VectorOptions<'_>, _: vector::StepOp<'a>) -> bool {
        let rt = Self::result_type(cr, op);
        let Some(lt) = Self::convert(cr, &rt) else { return false };
        cr.replace_by(op, llvm::StepVectorOp { res: lt, ..Default::default() });
        true
    }

    #[convert(vector::VectorScaleOp)]
    fn vscale<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: VectorOptions<'_>, _: vector::VectorScaleOp<'a>) -> bool {
        cr.replace_by(op, llvm::vscale { res: o.llvm.index(), ..Default::default() });
        true
    }
}
