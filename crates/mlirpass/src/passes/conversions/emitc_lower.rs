//! 转到 emitc 方言的公共部分：类型转换（MLIR `EmitCCommon/TypeConverter.cpp` 的 `EmitCTypeConverter` 加上
//! `populateEmitCSizeTTypeConversions`：`index` → `!emitc.size_t`）、emitc 类型的判断（`EmitC.cpp` 的 `isSupported*`）、
//! 按有无符号调整整数类型并插 `emitc.cast`（`ArithToEmitC.cpp` 的 `adaptIntegralTypeSignedness` / `adaptValueType`）。

use mlirformat::{Printer, Shaped};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Dim, TypeData, AttrData, FloatKind, OpId, ShapedKind, Signedness, Sym, Ty, ValueId, Context};
use mlirformat::dialects::emitc;

use crate::Rewriter;

/// 名为 `emitc.<name>` 的 emitc 类型，`body` 为尖括号里的原文（含尖括号）
pub(super) fn emitc_type(ctx: &Context, name: &str, body: Option<String>) -> Ty {
    crate::consts::raw_type(ctx, &format!("emitc.{name}"), /* body.map(|x| ctx.sym(x)) */ "")
}

/// `!emitc.size_t`
pub(super) fn size_t(ctx: &Context) -> Ty {
    emitc_type(ctx, "size_t", None)
}

/// `!emitc.ptrdiff_t`
pub(super) fn ptrdiff_t(ctx: &Context) -> Ty {
    emitc_type(ctx, "ptrdiff_t", None)
}

/// emitc 类型 `t` 的名字（去掉 `emitc.`）
fn emitc_name<'t>(t: Ty) -> Option<&'t str> {
    t.extended()?.name.strip_prefix("emitc.")
}

/// `size_t` / `ssize_t` / `ptrdiff_t`（上游 `isPointerWideType`）
pub(super) fn is_pointer_wide(t: Ty) -> bool {
    matches!(emitc_name(t), Some("size_t" | "ssize_t" | "ptrdiff_t"))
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
        TypeData::Tuple(ts) => ts.iter().all(|t| emitc_name(*t) != Some("array") && is_supported(ctx, *t)),
        _ if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::Tensor => {
            s.shape.as_ref().is_some_and(|d| d.iter().all(|d| matches!(d, Dim::Static(_)))) && emitc_name(s.elem) != Some("array") && is_supported(ctx, s.elem)
        }
        TypeData::Extended(_) => match emitc_name(t) {
            Some("opaque" | "ptr" | "array" | "size_t" | "ssize_t" | "ptrdiff_t") => true,
            _ => false,
        },
        _ => false,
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
        let dims: Vec<i64> = shape.iter().map(|d| if let Dim::Static(n) = d { Some(n) } else { None }).collect::<Option<_>>()?;
        if !s.extras.is_empty() || dims.contains(&0) {
            return None;
        }
        let elem = convert(ctx, s.elem, size_t_index)?;
        if dims.is_empty() {
            return Some(emitc_type(ctx, "ptr", Some(format!("<{elem}>", elem = Printer::type_text(ctx, elem)))));
        }
        let lead: Vec<String> = dims.iter().map(|d| format!("{d}x")).collect();
        return Some(emitc_type(ctx, "array", Some(format!("<{}{elem}>", lead.concat(), elem = Printer::type_text(ctx, elem)))));
    }
    is_supported(ctx, t).then(|| t.clone())
}

/// 上游 `adaptIntegralTypeSignedness`：整数改成要的有无符号；`size_t` 与 `ptrdiff_t` 互换；其余原样
pub(super) fn with_signedness(ctx: &Context, t: Ty, unsigned: bool) -> Ty {
    match ctx.ty_data(t) {
        TypeData::Integer { signedness, width } if (signedness == Signedness::Unsigned) != unsigned => {
            ctx.ty(TypeData::Integer { signedness: if unsigned { Signedness::Unsigned } else { Signedness::Signed }, width: *width })
        }
        _ if is_pointer_wide(t) && (emitc_name(t) == Some("size_t")) != unsigned => {
            if unsigned { size_t(ctx) } else { ptrdiff_t(ctx) }
        }
        _ => t.clone(),
    }
}

/// 上游 `adaptValueType`：`v` 不是 `ty` 类型时插 `emitc.cast`（在 `before` 之前）
pub(super) fn adapt(rw: &mut Rewriter<'_, '_>, v: ValueId, ty: Ty, before: OpId) -> ValueId {
    if rw.ssa().value(v).ty() == ty {
        return v;
    }
    let dest_ty = ty;
    let c = rw.create(&emitc::CastOp { source: v, dest: dest_ty, ..Default::default() }, before);
    rw.ssa().op(c).results()[0]
}
