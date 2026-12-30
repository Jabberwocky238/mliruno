//! aarch64 与 x86-64 选指令共用的寄存器类：llvm 类型放在哪类寄存器、占几个。不是 pass。
//!
//! 类对应的虚拟寄存器类型等目标差异在各自的 `emit.rs`（riscv 的类带 XLEN、可伸缩向量，另有一份）。

use alloc::vec::Vec;

use mlircontext::{AttrData, Context, Dim, FloatKind, ShapedKind, StaticSingleAssignment, Ty, TypeData, TypeTrait, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{AbiClass, ApInt, Shaped};

/// 寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Class {
    /// 通用寄存器，值的位宽（指针为 64）
    X(u32),
    /// 浮点寄存器：单精度 / 双精度
    F32,
    F64,
    /// 向量（一个 `v` / xmm 寄存器）：每道 `lane` 位，`float` 为浮点道，共 `bits` 位（`i1` 向量是比较结果的掩码，道宽 = 128 / 道数）。
    /// `bits` < 128 的是短向量（循环向量化里比最宽的道窄的值，SPEC 12.20）：放在寄存器低位，只做读写与加宽 / 截断
    V { lane: u32, float: bool, bits: u32 },
}

impl Class {
    /// llvm 类型放在哪类寄存器；放不下（向量、聚合、`i128` …）为 `None`
    pub(super) fn of(ctx: &Context, t: Ty) -> Option<Self> {
        match ctx.ty_data(t) {
            TypeData::Integer { width, .. } if width <= &64 => Some(Self::X(*width)),
            &TypeData::Index => Some(Self::X(64)),
            &TypeData::Float(FloatKind::F32) => Some(Self::F32),
            &TypeData::Float(FloatKind::F64) => Some(Self::F64),
            _ if llvm::LlvmPtr::of(t, ctx).is_some() => Some(Self::X(64)),
            _ if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::Vector => {
                let [Dim::Static(n)] = s.shape? else { return None };
                let n = u32::try_from(*n).ok()?;
                let (bits, float) = match ctx.ty_data(s.elem) {
                    TypeData::Integer { width: 1, .. } => (128 / n.max(1), false),
                    TypeData::Integer { width, .. } => (*width, false),
                    &TypeData::Float(FloatKind::F32) => (32, true),
                    &TypeData::Float(FloatKind::F64) => (64, true),
                    _ => return None,
                };
                let total = bits * n;
                (matches!(bits, 8 | 16 | 32 | 64) && matches!(total, 16 | 32 | 64 | 128)).then_some(Self::V { lane: bits, float, bits: total })
            }
            _ => None,
        }
    }

    /// llvm 类型占的各个寄存器：标量一个；`i128` 两个（低半、高半，同 LLVM 类型合法化的 `ExpandInteger`）
    pub(super) fn parts(ctx: &Context, t: Ty) -> Option<Vec<Self>> {
        match Self::of(ctx, t) {
            Some(c) => Some(alloc::vec![c]),
            None if is_wide(ctx, t) => Some(alloc::vec![Self::X(64), Self::X(64)]),
            None => None,
        }
    }

    /// 调用约定的分类
    pub(super) const fn abi(self) -> AbiClass {
        match self {
            Self::X(w) => AbiClass::Int(w),
            Self::F32 => AbiClass::F32,
            Self::F64 => AbiClass::F64,
            Self::V { bits, .. } => AbiClass::Vec(bits),
        }
    }

    /// 整数位宽；浮点为 `None`
    pub(super) const fn width(self) -> Option<u32> {
        match self {
            Self::X(w) => Some(w),
            _ => None,
        }
    }

    /// 标量浮点（不含向量）
    pub(super) const fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }
}

/// `i1` 向量（寄存器里每道展开成全 0 / 全 1，内存里是按位压紧的，不能直接存取）
pub(super) fn is_mask(ctx: &Context, t: Ty) -> bool {
    Shaped::of(t, ctx).is_some_and(|s| s.kind == ShapedKind::Vector && matches!(ctx.ty_data(s.elem), TypeData::Integer { width: 1, .. }))
}

/// `i128`：放在一对通用寄存器里（见 `behaviors/select/wide.rs`）
pub(super) fn is_wide(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Integer { width: 128, .. })
}

/// 值 `v` 若是 `i128` 常量（`llvm.mlir.constant`），它的值
pub(super) fn wide_const(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i128> {
    let ctx = ssa.ctx();
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    if !is_wide(ctx, c.res) || !matches!(ctx.attr_data(c.value), AttrData::Int { .. } | AttrData::WideInt { .. }) {
        return None;
    }
    // 按 128 位读（负数、超出 i128 的无符号写法都按 2^128 回绕）
    Some(ApInt::of_attr(ctx, c.value, ctx.int(128))?.signed())
}
