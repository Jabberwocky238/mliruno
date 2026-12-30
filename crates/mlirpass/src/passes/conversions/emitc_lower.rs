//! 转到 emitc 方言的公共部分：类型转换（MLIR `EmitCCommon/TypeConverter.cpp` 的 `EmitCTypeConverter` 加上
//! `populateEmitCSizeTTypeConversions`：`index` → `!emitc.size_t`）、emitc 类型的判断（`EmitC.cpp` 的 `isSupported*`）、
//! 按有无符号调整整数类型并插 `emitc.cast`（`ArithToEmitC.cpp` 的 `adaptIntegralTypeSignedness` / `adaptValueType`）。

use mlirformat::Shaped;
use alloc::vec::Vec;

use mlircontext::{Attr, Dim, TypeData, FloatKind, OpId, ShapedKind, Signedness, Ty, ValueId, Context, TypeTrait};
use mlirformat::dialects::emitc;

use crate::RuleRewriter;


/// `!emitc.size_t`
pub(super) fn size_t(ctx: &Context) -> Ty {
    emitc::SizeTType.ty(ctx)
}

/// `!emitc.ptrdiff_t`
pub(super) fn ptrdiff_t(ctx: &Context) -> Ty {
    emitc::PtrDiffTType.ty(ctx)
}

/// `size_t` / `ssize_t` / `ptrdiff_t`（上游 `isPointerWideType`）
pub(super) fn is_pointer_wide(ctx: &Context, t: Ty) -> bool {
    emitc::SizeTType::of(t, ctx).is_some() || emitc::SignedSizeTType::of(t, ctx).is_some() || emitc::PtrDiffTType::of(t, ctx).is_some()
}

/// 上游 `isSupportedIntegerType`：1、8、16、32、64 位整数
pub(super) fn is_supported_int(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Integer { width: 1 | 8 | 16 | 32 | 64, .. })
}

/// 上游 `isSupportedFloatType`：f16、bf16、f32、f64
pub(super) fn is_supported_float(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Float(FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64))
}

/// 上游 `isSupportedEmitCType`
fn is_supported(ctx: &Context, t: Ty) -> bool {
    match ctx.ty_data(t) {
        &TypeData::Index => true,
        TypeData::Integer { .. } => is_supported_int(ctx, t),
        TypeData::Float(_) => is_supported_float(ctx, t),
        TypeData::Tuple(ts) => ts.iter().all(|t| emitc::ArrayType::of(*t, ctx).is_none() && is_supported(ctx, *t)),
        _ if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::Tensor => {
            s.shape.as_ref().is_some_and(|d| d.iter().all(|d| matches!(d, Dim::Static(_)))) && emitc::ArrayType::of(s.elem, ctx).is_none() && is_supported(ctx, s.elem)
        }
        _ => is_pointer_wide(ctx, t) || emitc::OpaqueType::of(t, ctx).is_some() || emitc::PointerType::of(t, ctx).is_some() || emitc::ArrayType::of(t, ctx).is_some(),
    }
}

/// 转到 emitc 时的类型转换（上游 `EmitCTypeConverter`）
#[derive(Clone, Copy, Default)]
pub(super) struct EmitcTypes {
    /// `index` → `!emitc.size_t`（上游 `populateEmitCSizeTTypeConversions`，arith 的规则会加上它）
    size_t: bool,
}

impl EmitcTypes {
    /// 带 `index` → `!emitc.size_t`
    pub(super) const SIZE_T: Self = Self { size_t: true };

    /// `size_t` 为真时带上 `index` → `!emitc.size_t`
    pub(super) fn new(size_t: bool) -> Self {
        Self { size_t }
    }

    /// 转换后的类型；转不了时为 `None`
    pub(super) fn convert(self, ctx: &Context, t: Ty) -> Option<Ty> {
        convert(ctx, t, self.size_t)
    }
}

fn convert(ctx: &Context, t: Ty, size_t_index: bool) -> Option<Ty> {
    if size_t_index && t == Ty::INDEX {
        return Some(size_t(ctx));
    }
    if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::MemRef
    {
        // 静态形状、恒等布局、没有长度为 0 的维
        let shape = s.shape.as_ref()?;
        let dims: Vec<i64> = shape.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
        if !s.extras.is_empty() || dims.contains(&0) {
            return None;
        }
        let elem = convert(ctx, s.elem, size_t_index)?;
        if dims.is_empty() {
            return Some(emitc::PointerType { pointee: elem }.ty(ctx));
        }
        return Some(emitc::ArrayType { shape: dims, elem }.ty(ctx));
    }
    is_supported(ctx, t).then_some(t)
}

/// 上游 `adaptIntegralTypeSignedness`：整数改成要的有无符号；`size_t` 与 `ptrdiff_t` 互换；其余原样
pub(super) fn with_signedness(ctx: &Context, t: Ty, unsigned: bool) -> Ty {
    match ctx.ty_data(t) {
        TypeData::Integer { signedness, width } if (*signedness == Signedness::Unsigned) != unsigned => {
            ctx.ty(TypeData::Integer { signedness: if unsigned { Signedness::Unsigned } else { Signedness::Signed }, width: *width })
        }
        _ if is_pointer_wide(ctx, t) && emitc::SizeTType::of(t, ctx).is_some() != unsigned => {
            if unsigned { size_t(ctx) } else { ptrdiff_t(ctx) }
        }
        _ => t,
    }
}

/// 上游 `adaptValueType`：`v` 不是 `ty` 类型时插 `emitc.cast`（在 `before` 之前）
pub(super) fn adapt(rw: &mut RuleRewriter<'_, '_>, v: ValueId, ty: Ty, before: OpId) -> ValueId {
    if rw.ssa().value(v).ty() == ty {
        return v;
    }
    rw.create_value(&emitc::CastOp { source: v, dest: ty, ..Default::default() }, before)
}

/// `!emitc.lvalue<t>`
pub(super) fn lvalue(ctx: &Context, t: Ty) -> Ty {
    emitc::LValueType { value: t }.ty(ctx)
}

/// `emitc.constant`
pub(super) fn constant(rw: &mut RuleRewriter<'_, '_>, attr: Attr, result: Ty, before: OpId) -> ValueId {
    rw.create_value(&emitc::ConstantOp { value: attr, result, ..Default::default() }, before)
}
