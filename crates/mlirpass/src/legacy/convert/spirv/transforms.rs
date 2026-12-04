use alloc::vec::Vec;

use mlirformat::spirv_types::SpirvType;
use mlirformat::{Attribute, Const, Scalar, Type};

use super::VulkanLayout;
use crate::{Body, OpId};
use mlirformat::spirv;

impl VulkanLayout {
    pub(crate) fn is_legal(t: &Type<'_>) -> bool {
        let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(t) else { return true };
        let Ok(SpirvType::Struct { members, .. }) = SpirvType::try_from(&*pointee) else { return true };
        if !matches!(&*storage, "Uniform" | "StorageBuffer" | "PushConstant" | "PhysicalStorageBuffer") {
            return true;
        }
        let ms = members.unwrap_or_default();
        ms.is_empty() || ms.iter().any(|m| m.offset.is_some())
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

fn insert_index(body: &Body<'_>, op: OpId) -> Option<i64> {
    let Some(Attribute::Array(idx)) = body[op].get("indices") else { return None };
    let [i] = &idx[..] else { return None };
    Const::try_from(i).ok()?.as_int().map(|v| v.signed() as i64)
}

pub(crate) fn insertion_chain(body: &Body<'_>, mut op: OpId) -> Option<Vec<OpId>> {
    let ty = &body[body[op].operands()[1]].ty;
    if matches!(SpirvType::try_from(ty), Ok(SpirvType::CoopMatrix { .. })) {
        return None;
    }
    let n = composite_len(ty)?;
    let mut index = insert_index(body, op)?;
    if index + 1 != n as i64 {
        return None;
    }
    let mut chain = alloc::vec![op; n];
    loop {
        chain[index as usize] = op;
        if index == 0 {
            return Some(chain);
        }
        op = body.def_op(body[op].operands()[1]).filter(|d| body[*d].is::<spirv::CompositeInsertOp>())?;
        index -= 1;
        if insert_index(body, op)? != index {
            return None;
        }
    }
}

pub(crate) fn is_composite(t: &Type<'_>) -> bool {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Array { .. } | SpirvType::RuntimeArray { .. } | SpirvType::Struct { .. } | SpirvType::Matrix { .. } | SpirvType::CoopMatrix { .. } | SpirvType::TensorArm { .. }) => true,
        Ok(_) => false,
        Err(()) => super::TargetEnv::is_valid_vector(t),
    }
}

pub(crate) fn splat<'a>(value: &Attribute<'a>, ty: Option<&Type<'a>>) -> Option<(Attribute<'a>, usize)> {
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
        Scalar::Int(v) if elem == Type::I1 => Attribute::Bool(!v.is_zero()),
        v => Const::scalar(v, elem).into(),
    };
    let n = match SpirvType::try_from(&c.ty) {
        Ok(SpirvType::CoopMatrix { rows, cols, .. }) => (rows * cols) as usize,
        Ok(_) => composite_len(&c.ty)?,
        Err(()) => c.ty.element_count()?,
    };
    Some((one, n))
}

fn element_type<'a>(a: &Attribute<'a>) -> Option<Type<'a>> {
    match a {
        Attribute::Array(es) => Some(SpirvType::Array { len: es.len() as u32, elem: element_type(es.first()?)?.into(), stride: 0 }.into()),
        a => Const::try_from(a).ok().map(|c| c.ty),
    }
}
