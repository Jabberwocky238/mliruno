//! `spirv-promote-to-replicated-constants` (upstream `ConversionToReplicatedConstantCompositePass`):
//! a `spirv.Constant` of a splat composite becomes `spirv.EXT.ConstantCompositeReplicate` of its
//! one value, a `spirv.SpecConstantComposite` of one constituent repeated
//! `spirv.EXT.SpecConstantCompositeReplicate`

use alloc::vec::Vec;
use mlircontext::{At, Attribute, Const, Contains, Dim, Error, FloatKind, OpId, Scalar, ShapedKind, Type, SSA};
use mlirformat::spirv::{self, SpirvType};
use moremath::Executor;

use crate::pass::{Options, Pass};

/// The ops the pass looks at or makes
pub(crate) trait ReplicateRegistry<'a>: mlirformat::Registry<'a> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::SpecConstantCompositeOp<'a>> + Contains<spirv::EXTConstantCompositeReplicateOp<'a>> + Contains<spirv::EXTSpecConstantCompositeReplicateOp<'a>> {}

impl<'a, O> ReplicateRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::SpecConstantCompositeOp<'a>> + Contains<spirv::EXTConstantCompositeReplicateOp<'a>> + Contains<spirv::EXTSpecConstantCompositeReplicateOp<'a>> {}

fn is_scalar(t: &Type<'_>) -> bool {
    match t {
        Type::Integer { width, .. } => matches!(width, 1 | 8 | 16 | 32 | 64),
        Type::Float(k) => matches!(k, FloatKind::F8E4M3FN | FloatKind::F8E5M2 | FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64),
        _ => false,
    }
}

/// A vector type SPIR-V has (2, 3, 4, 8 or 16 scalars)
fn is_valid_vector(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector && matches!(s.shape.as_deref(), Some([Dim::Static(2 | 3 | 4 | 8 | 16)])) && is_scalar(&s.elem))
}

fn is_composite(t: &Type<'_>) -> bool {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Array { .. } | SpirvType::RuntimeArray { .. } | SpirvType::Struct { .. } | SpirvType::Matrix { .. } | SpirvType::CoopMatrix { .. } | SpirvType::TensorArm { .. }) => true,
        Ok(_) => false,
        Err(()) => is_valid_vector(t),
    }
}

fn composite_len(t: &Type<'_>) -> Option<usize> {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Array { len, .. }) => Some(len as usize),
        Ok(SpirvType::Struct { members: Some(ms), .. }) => Some(ms.len()),
        Ok(SpirvType::Matrix { cols, .. }) => Some(cols as usize),
        Ok(SpirvType::TensorArm { shape: Some(dims), .. }) => Some(dims.iter().product::<i64>() as usize),
        Ok(_) => None,
        Err(()) => matches!(t, Type::Shaped(_)).then(|| t.element_count()).flatten(),
    }
}

fn element_type<'a>(a: &Attribute<'a>) -> Option<Type<'a>> {
    match a {
        Attribute::Array(es) => Some(SpirvType::array(es.len() as u32, element_type(es.first()?)?, 0)),
        a => Const::try_from(a).ok().map(|c| c.ty),
    }
}

/// The one value `value` (of composite type `ty`) repeats and how many times, where it is a splat
fn splat<'a>(value: &Attribute<'a>, ty: Option<&Type<'a>>) -> Option<(Attribute<'a>, usize)> {
    if !is_composite(ty?) {
        return None;
    }
    if let Attribute::Array(es) = value {
        let first = es.first()?;
        if !es.iter().all(|e| e == first) {
            return None;
        }
        let inner_ty = element_type(first);
        return Some(match splat(first, inner_ty.as_ref()) {
            Some((a, n)) => (a, n * es.len()),
            None => (first.clone(), es.len()),
        });
    }
    let c = Const::try_from(value).ok().or_else(|| {
        let Attribute::Builtin { name, body, ty: Some(t) } = value else { return None };
        let Ok(SpirvType::TensorArm { shape: Some(dims), elem }) = SpirvType::try_from(t) else { return None };
        let c = Const::try_from(&Attribute::Builtin { name: name.clone(), body: body.clone(), ty: Some(Type::tensor(&dims, (*elem).clone())) }).ok()?;
        Some(Const { ty: t.clone(), ..c })
    })?;
    if !c.elements || !c.is_splat() {
        return None;
    }
    let elem = match SpirvType::try_from(&c.ty) {
        Ok(SpirvType::TensorArm { elem, .. }) => (*elem).clone(),
        _ => c.ty.element_type().clone(),
    };
    let one = match c.at(0) {
        Scalar::Int(v) if elem == Type::int(1) => Attribute::Bool(!v.is_zero()),
        v => Const::scalar(v, elem).into(),
    };
    let n = match SpirvType::try_from(&c.ty) {
        Ok(SpirvType::CoopMatrix { rows, cols, .. }) => (rows * cols) as usize,
        Ok(_) => composite_len(&c.ty)?,
        Err(()) => c.ty.element_count()?,
    };
    Some((one, n))
}

/// The replicated form of constant `o`, made before it (`None`: it is not a splat)
fn replicate<'a, O: ReplicateRegistry<'a>>(ssa: &mut SSA<'a, O>, o: OpId) -> Option<OpId> {
    let loc = ssa.loc(o).cloned();
    if let Some(c) = ssa.get::<spirv::ConstantOp<'a>>(o) {
        let ty = ssa.value_type(ssa.result(o, 0)).clone();
        let (value, n) = splat(&c.value, Some(&ty))?;
        if n == 1 {
            return None;
        }
        let r = ssa.create(spirv::EXTConstantCompositeReplicateOp { value }, spirv::EXTConstantCompositeReplicateOp::state(spirv::EXTConstantCompositeReplicateOpParts { replicated_constant: ty }, Vec::new(), loc));
        ssa.insert(r, At::Before(o));
        let (from, to) = (ssa.result(o, 0), ssa.result(r, 0));
        ssa.replace_all_uses(from, to);
        return Some(r);
    }
    let s = ssa.get::<spirv::SpecConstantCompositeOp<'a>>(o)?;
    let Attribute::Type(ty) = &s.type_ else { return None };
    if !is_composite(ty) {
        return None;
    }
    let Attribute::Array(parts) = &s.constituents else { return None };
    if parts.len() == 1 || !parts.iter().all(|p| *p == parts[0]) || !matches!(&parts[0], Attribute::SymbolRef(p) if p.len() == 1) {
        return None;
    }
    let op = spirv::EXTSpecConstantCompositeReplicateOp { type_: s.type_.clone(), sym_name: s.sym_name.clone(), constituent: parts[0].clone() };
    let r = ssa.create(op, spirv::EXTSpecConstantCompositeReplicateOp::state(spirv::EXTSpecConstantCompositeReplicateOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), loc));
    ssa.insert(r, At::Before(o));
    Some(r)
}

/// `spirv-promote-to-replicated-constants`, on a `spirv.module`
pub struct SpirvPromoteToReplicatedConstants;

impl<'a, O: ReplicateRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for SpirvPromoteToReplicatedConstants {
    const NAME: &'static str = "spirv-promote-to-replicated-constants";
    const ANCHOR: Option<&'static str> = Some("spirv.module");

    fn run(ssa: &mut SSA<'a, O>, module: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let ops: Vec<OpId> = ssa.postorder(module).into_iter().filter(|o| *o != module).collect();
        for o in ops {
            if replicate(ssa, o).is_some() {
                ssa.erase(o);
            }
        }
        Ok(())
    }
}
