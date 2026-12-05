//! SPIR-V's types as the passes see them: scalars, vectors and composites SPIR-V has, and the
//! Vulkan layout of a pointee (upstream `VulkanLayoutUtils`)

use alloc::vec::Vec;
use mlircontext::{Dim, FloatKind, ShapedKind, Type};
use mlirformat::spirv::{SpirvMember, SpirvType};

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

pub(super) fn is_composite(t: &Type<'_>) -> bool {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Array { .. } | SpirvType::RuntimeArray { .. } | SpirvType::Struct { .. } | SpirvType::Matrix { .. } | SpirvType::CoopMatrix { .. } | SpirvType::TensorArm { .. }) => true,
        Ok(_) => false,
        Err(()) => is_valid_vector(t),
    }
}

pub(super) fn composite_len(t: &Type<'_>) -> Option<usize> {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Array { len, .. }) => Some(len as usize),
        Ok(SpirvType::Struct { members: Some(ms), .. }) => Some(ms.len()),
        Ok(SpirvType::Matrix { cols, .. }) => Some(cols as usize),
        Ok(SpirvType::TensorArm { shape: Some(dims), .. }) => Some(dims.iter().product::<i64>() as usize),
        Ok(_) => None,
        Err(()) => matches!(t, Type::Shaped(_)).then(|| t.element_count()).flatten(),
    }
}

/// `t` with the offsets and strides of the Vulkan layout, its size and alignment
pub(super) fn decorate<'a>(t: &Type<'a>) -> Option<(Type<'a>, u64, u64)> {
    if is_scalar(t) {
        let w = u64::from(t.bit_width()?);
        let a = if w == 1 { 1 } else { w / 8 };
        return Some((t.clone(), a, a));
    }
    if let Type::Shaped(s) = t
        && s.kind == ShapedKind::Vector
    {
        let n = t.element_count()? as u64;
        let (e, size, align) = decorate(&s.elem)?;
        return Some((Type::vector(&[n as i64], &[false], e), size * n, if n == 2 { align * 2 } else { align * 4 }));
    }
    match SpirvType::try_from(t).ok()? {
        SpirvType::Struct { name: None, members: Some(ms), .. } if ms.is_empty() => Some((t.clone(), 0, 1)),
        SpirvType::Struct { name: None, members: Some(ms), .. } => {
            let (mut at, mut align) = (0u64, 1u64);
            let mut out = Vec::new();
            for m in &ms {
                let (mt, size, a) = decorate(&m.ty)?;
                at = at.div_ceil(a) * a;
                out.push(SpirvMember { ty: mt, offset: Some(at as u32), decorations: m.decorations.clone() });
                at = at.saturating_add(size);
                align = align.max(a);
            }
            let st = SpirvType::Struct { name: None, members: Some(out), decorations: Vec::new() };
            Some((st.into(), at.div_ceil(align) * align, align))
        }
        SpirvType::Array { len, elem, .. } => {
            let (e, size, a) = decorate(&elem)?;
            Some((SpirvType::array(len, e, size as u32), size * u64::from(len), a))
        }
        SpirvType::RuntimeArray { elem, .. } => {
            let (e, size, a) = decorate(&elem)?;
            Some((SpirvType::rtarray(e, size as u32), u64::MAX, a))
        }
        SpirvType::Matrix { cols, column } => {
            let rows = column.element_count()? as u64;
            let (_, es, a) = decorate(column.element_type())?;
            Some((t.clone(), es * rows * u64::from(cols), a))
        }
        _ => None,
    }
}

/// Whether pointer type `t` needs no layout: not to a struct in a storage class that has one, or
/// to one with offsets already
pub(super) fn layout_legal(t: &Type<'_>) -> bool {
    let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(t) else { return true };
    let Ok(SpirvType::Struct { members, .. }) = SpirvType::try_from(&*pointee) else { return true };
    if !matches!(&*storage, "Uniform" | "StorageBuffer" | "PushConstant" | "PhysicalStorageBuffer") {
        return true;
    }
    let ms = members.unwrap_or_default();
    ms.is_empty() || ms.iter().any(|m| m.offset.is_some())
}
