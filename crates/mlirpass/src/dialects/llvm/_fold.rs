//! The folds of llvm's ops (upstream `LLVMDialect.cpp`): extractvalue through insertvalue and
//! constants, icmp of equal or alloca-vs-null operands, chains of casts, zext / shl / or of
//! constants, constant GEP indices, the constant-like ops to their values; and how llvm makes its
//! constants

use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Dim, OpId, Registry, Scalar, Type, ValueId, SSA};
use mlirformat::llvm::{self, LlvmType};

use crate::rewrite::{FoldResult, Folded, Materialize, Operands, Rewriter};

/// What llvm's folds ask of a registry: the ops they read and make
pub(super) trait LlvmRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<llvm::ExtractValueOp<'a>>
    + Contains<llvm::InsertValueOp<'a>>
    + Contains<llvm::AllocaOp<'a>>
    + Contains<llvm::ZeroOp<'a>>
    + Contains<llvm::BitcastOp<'a>>
    + Contains<llvm::AddrSpaceCastOp<'a>>
    + Contains<llvm::GEPOp<'a>>
    + Contains<llvm::ConstantOp<'a>>
    + Contains<llvm::AddressOfOp<'a>>
    + Contains<llvm::UndefOp<'a>>
    + Contains<llvm::PoisonOp<'a>>
    + Contains<llvm::MetadataAsValueOp<'a>>
{
}

impl<'a, O> LlvmRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<llvm::ExtractValueOp<'a>>
        + Contains<llvm::InsertValueOp<'a>>
        + Contains<llvm::AllocaOp<'a>>
        + Contains<llvm::ZeroOp<'a>>
        + Contains<llvm::BitcastOp<'a>>
        + Contains<llvm::AddrSpaceCastOp<'a>>
        + Contains<llvm::GEPOp<'a>>
        + Contains<llvm::ConstantOp<'a>>
        + Contains<llvm::AddressOfOp<'a>>
        + Contains<llvm::UndefOp<'a>>
        + Contains<llvm::PoisonOp<'a>>
        + Contains<llvm::MetadataAsValueOp<'a>>
{
}

fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The value of `v` if a constant-like op of llvm defines it
fn constant_of<'a, O: LlvmRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    if let Some(c) = def_of::<O, llvm::ConstantOp<'a>>(ssa, v).and_then(|d| ssa.get::<llvm::ConstantOp<'a>>(d)) {
        return Some(c.value.clone());
    }
    // the other constant-like ops of llvm, as their folds give them (upstream `m_Constant`)
    let d = ssa.defining_op(v)?;
    if ssa.is::<llvm::ZeroOp<'a>>(d) {
        return match zero(ssa, d) {
            FoldResult::Results(mut r) if r.len() == 1 => match r.pop() {
                Some(Folded::Attr(a)) => Some(a),
                _ => None,
            },
            _ => None,
        };
    }
    let name = if ssa.is::<llvm::UndefOp<'a>>(d) { "llvm.undef" } else if ssa.is::<llvm::PoisonOp<'a>>(d) { "llvm.poison" } else { return None };
    Some(Attribute::dialect(name, ""))
}

fn result_ty<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId) -> Type<'a> {
    ssa.value_type(ssa.result(op, 0)).clone()
}

fn positions<'a, O: LlvmRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<i64> {
    let p = ssa.get::<llvm::ExtractValueOp<'a>>(op).map(|e| &e.position).or_else(|| ssa.get::<llvm::InsertValueOp<'a>>(op).map(|i| &i.position));
    p.and_then(Attribute::dense_values).unwrap_or_default()
}

fn element_at(attr: Attribute<'_>, i: i64) -> Option<Attribute<'_>> {
    let i = usize::try_from(i).ok()?;
    match attr {
        Attribute::Array(xs) => xs.into_iter().nth(i),
        Attribute::Extended { ref ext, .. } if matches!(&*ext.name, "llvm.zero" | "llvm.undef" | "llvm.poison") => Some(attr),
        a => {
            let c = Const::elements_attr(&a)?;
            if c.ty.shape().is_none_or(|d| d.len() != 1) || i >= c.ty.element_count()? {
                return None;
            }
            let elem = c.ty.element_type().clone();
            Some(Const::scalar(c.at(i), elem).into())
        }
    }
}

pub(super) fn extract_value<'a, O: LlvmRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let set = |ssa: &mut SSA<'a, O>, p: &[i64], c: ValueId| {
        if let Some(e) = ssa.get_mut::<llvm::ExtractValueOp<'a>>(op) {
            e.position = Attribute::dense_i64(p);
        }
        ssa.set_operand(op, 0, c);
    };
    let container = ssa.operand(op, 0);
    if let Some(prev) = def_of::<O, llvm::ExtractValueOp<'a>>(ssa, container) {
        let mut p = positions(ssa, prev);
        p.extend(positions(ssa, op));
        let c = ssa.operand(prev, 0);
        set(ssa, &p, c);
        return FoldResult::InPlace;
    }
    if let Some(mut attr) = constant_of(ssa, container) {
        for p in positions(ssa, op) {
            match element_at(attr, p) {
                Some(x) => attr = x,
                None => return FoldResult::Failed,
            }
        }
        return Folded::Attr(attr).into();
    }
    let mut cur = container;
    let mut extract = positions(ssa, op);
    while let Some(ins) = def_of::<O, llvm::InsertValueOp<'a>>(ssa, cur) {
        let ip = positions(ssa, ins);
        if extract == ip {
            return Folded::Value(ssa.operand(ins, 1)).into();
        }
        if extract.len() > ip.len() && extract[..ip.len()] == ip[..] {
            cur = ssa.operand(ins, 1);
            extract.drain(..ip.len());
            continue;
        }
        if ip.len() > extract.len() && ip[..extract.len()] == extract[..] {
            break;
        }
        cur = ssa.operand(ins, 0);
    }
    if cur == container {
        return FoldResult::Failed;
    }
    set(ssa, &extract, cur);
    FoldResult::InPlace
}

pub(super) fn icmp<'a, O: LlvmRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let pred = mlirformat::Registry::prop(ssa.op(op), "predicate").and_then(|a| if let Attribute::Int { lit, .. } = a { lit.parse::<i64>().ok() } else { None });
    let Some(pred @ (0 | 1)) = pred else { return FoldResult::Failed };
    let (l, r) = (ssa.operand(op, 0), ssa.operand(op, 1));
    let ty = result_ty(ssa, op);
    let boolean = |v: bool| match &ty {
        Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), ty.clone()).into(),
        _ => Attribute::Bool(v),
    };
    if l == r {
        return Folded::Attr(boolean(pred == 0)).into();
    }
    if def_of::<O, llvm::AllocaOp<'a>>(ssa, l).is_some() && def_of::<O, llvm::ZeroOp<'a>>(ssa, r).is_some() {
        return Folded::Attr(boolean(pred == 1)).into();
    }
    if def_of::<O, llvm::ZeroOp<'a>>(ssa, l).is_some() && def_of::<O, llvm::AllocaOp<'a>>(ssa, r).is_some() {
        ssa.set_operand(op, 0, r);
        ssa.set_operand(op, 1, l);
        return FoldResult::InPlace;
    }
    FoldResult::Failed
}

/// Folds a cast of nothing, or of a cast of its kind `C` (`llvm.bitcast`, `llvm.addrspacecast`)
pub(super) fn chainable_cast<'a, O: LlvmRegistry<'a> + Contains<C>, C>(ssa: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let arg = ssa.operand(op, 0);
    let rt = result_ty(ssa, op);
    if *ssa.value_type(arg) == rt {
        return Folded::Value(arg).into();
    }
    if let Some(prev) = def_of::<O, C>(ssa, arg) {
        let inner = ssa.operand(prev, 0);
        if *ssa.value_type(inner) == rt {
            return Folded::Value(inner).into();
        }
        ssa.set_operand(op, 0, inner);
        return FoldResult::InPlace;
    }
    FoldResult::Failed
}

pub(super) fn gep<'a, O: LlvmRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, consts: Operands<'_, 'a>) -> FoldResult<'a> {
    const DYN: i64 = i32::MIN as i64;
    let Some(raw) = ssa.get::<llvm::GEPOp<'a>>(op).and_then(|g| g.raw_constant_indices.dense_values()) else { return FoldResult::Failed };
    let base = ssa.operand(op, 0);
    let dynamic: Vec<_> = ssa.operands(op)[1..].to_vec();
    let const_of = |k: usize| consts.get(1 + k).cloned().flatten().and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()).map(|i| i.signed());
    let rt = result_ty(ssa, op);
    if *ssa.value_type(base) == rt && raw.len() == 1 {
        let v = if raw[0] == DYN { const_of(0) } else { Some(i128::from(raw[0])) };
        if v == Some(0) {
            return Folded::Value(base).into();
        }
    }
    let mut changed = false;
    let mut new_raw = Vec::new();
    let mut new_dyn = Vec::new();
    let mut k = 0;
    for r in &raw {
        if *r != DYN {
            new_raw.push(*r);
            continue;
        }
        match const_of(k).filter(|v| *v >= i128::from(i32::MIN) && *v <= i128::from(i32::MAX)) {
            Some(v) => {
                new_raw.push(v as i64);
                changed = true;
            }
            None => {
                new_raw.push(DYN);
                new_dyn.push(dynamic[k]);
            }
        }
        k += 1;
    }
    if !changed {
        return FoldResult::Failed;
    }
    // the operand groups as declared: base (0), dynamicIndices (1)
    ssa.set_operand_group(op, 1, &new_dyn);
    if let Some(g) = ssa.get_mut::<llvm::GEPOp<'a>>(op) {
        g.raw_constant_indices = Attribute::dense_i32(&new_raw);
    }
    FoldResult::InPlace
}

pub(super) fn zext<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId, consts: Operands<'_, 'a>) -> FoldResult<'a> {
    let ty = result_ty(ssa, op);
    let Some(c) = consts.first().cloned().flatten().and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements) else { return FoldResult::Failed };
    let Some(Scalar::Int(i)) = c.values.first().copied() else { return FoldResult::Failed };
    let w = ty.int_width().map_or(64, |w| w.0);
    Folded::Attr(Const::int(i.zext(w), ty).into()).into()
}

/// `llvm.shl` (`shl`) or `llvm.or` of two constants
pub(super) fn shl_or<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId, consts: Operands<'_, 'a>, shl: bool) -> FoldResult<'a> {
    let ty = result_ty(ssa, op);
    let int = |k: usize| consts.get(k).cloned().flatten().and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int());
    let Some(r) = int(1) else { return FoldResult::Failed };
    if shl {
        let w = ty.int_width().map_or(64, |w| w.0);
        if r.unsigned() >= u128::from(w) {
            return FoldResult::Failed;
        }
    }
    let Some(l) = int(0) else { return FoldResult::Failed };
    let v = if shl { l.shl(r.unsigned() as u32) } else { l.or(r) };
    Folded::Attr(Const::int(v, ty).into()).into()
}

pub(super) fn shuffle_vector<'a, O: Registry + Contains<llvm::ShuffleVectorOp<'a>>>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let v1 = ssa.operand(op, 0);
    let single = matches!(ssa.value_type(v1), Type::Shaped(s) if s.shape.as_deref() == Some(&[Dim::Static(1)][..]));
    let mask = ssa.get::<llvm::ShuffleVectorOp<'a>>(op).and_then(|s| s.mask.dense_values()).unwrap_or_default();
    if single && mask == [0] { Folded::Value(v1).into() } else { FoldResult::Failed }
}

pub(super) fn zero<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let ty = result_ty(ssa, op);
    let zero = match &ty {
        Type::Integer { .. } | Type::Index => Some(Attribute::Int { lit: "0".into(), ty: Some(ty.clone()) }),
        Type::Float(_) => Some(Attribute::Float { lit: "0.000000e+00".into(), ty: Some(ty.clone()) }),
        _ => None,
    };
    Folded::Attr(zero.unwrap_or_else(|| Attribute::dialect("llvm.zero", ""))).into()
}

const METADATA_ATTRS: [&str; 4] = ["llvm.md_string", "llvm.md_constant", "llvm.md_func", "llvm.md_node"];

/// llvm's constants (upstream `LLVMDialect::materializeConstant`): an address of a symbol, an
/// undef / poison / zero, a metadata value, or an `llvm.mlir.constant`
pub struct LlvmConstants;

impl<'a, O: LlvmRegistry<'a>> Materialize<'a, O> for LlvmConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        let res = ty.clone();
        let none = Vec::new;
        Some(match value {
            Attribute::SymbolRef(_) if matches!(LlvmType::try_from(ty), Ok(LlvmType::Ptr(_))) => {
                r.put(llvm::AddressOfOp { global_name: value.clone(), ..Default::default() }, llvm::AddressOfOp::state(llvm::AddressOfOpParts { res }, none(), None))
            }
            Attribute::Extended { ext, .. } if ext.name == "llvm.undef" => r.put(llvm::UndefOp::default(), llvm::UndefOp::state(llvm::UndefOpParts { res }, none(), None)),
            Attribute::Extended { ext, .. } if ext.name == "llvm.poison" => r.put(llvm::PoisonOp::default(), llvm::PoisonOp::state(llvm::PoisonOpParts { res }, none(), None)),
            Attribute::Extended { ext, .. } if ext.name == "llvm.zero" => r.put(llvm::ZeroOp::default(), llvm::ZeroOp::state(llvm::ZeroOpParts { res }, none(), None)),
            Attribute::Extended { ext, .. } if METADATA_ATTRS.contains(&&*ext.name) && matches!(LlvmType::try_from(ty), Ok(LlvmType::Metadata)) => {
                r.put(llvm::MetadataAsValueOp { metadata: value.clone(), ..Default::default() }, llvm::MetadataAsValueOp::state(llvm::MetadataAsValueOpParts { res }, none(), None))
            }
            Attribute::Int { .. } | Attribute::Float { .. } | Attribute::Bool(_) | Attribute::Builtin { .. } => {
                r.put(llvm::ConstantOp { value: value.clone(), ..Default::default() }, llvm::ConstantOp::state(llvm::ConstantOpParts { res }, none(), None))
            }
            _ => return None,
        })
    }
}
