//! llvm 方言的类型（上游 `LLVMTypes.td`、`LLVMTypeSyntax.cpp`）。类型里的 llvm 类型省掉 `!llvm.` 前缀：`!llvm.array<2 x ptr>`。

use alloc::string::String;

use mlircontext::{Context, FloatKind, ShapedKind, Signedness, Ty, TypeData, TypeTrait};

use crate::{Cursor, ParseError, Printer};
use crate::traits::LlvmTy;

mod llvm_array;
mod llvm_byte;
mod llvm_func;
mod llvm_label;
mod llvm_metadata;
mod llvm_ppc_fp128;
mod llvm_ptr;
mod llvm_struct;
mod llvm_target;
mod llvm_void;
mod llvm_x86_amx;

pub use llvm_array::LlvmArray;
pub use llvm_byte::LlvmByte;
pub use llvm_func::LlvmFunc;
pub use llvm_label::LlvmLabel;
pub use llvm_metadata::LlvmMetadata;
pub use llvm_ppc_fp128::LlvmPpcFp128;
pub use llvm_ptr::LlvmPtr;
pub use llvm_struct::LlvmStruct;
pub use llvm_target::LlvmTarget;
pub use llvm_void::LlvmVoid;
pub use llvm_x86_amx::LlvmX86Amx;

impl LlvmTy {
    /// llvm 类型里的类型：完整写法，或省掉前缀的 llvm 类型（上游 `parsePrettyLLVMType`）
    pub(crate) fn parse(p: &mut Cursor<'_, '_>) -> Result<Ty, ParseError> {
        p.ws();
        let at = p.pos();
        if !p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            return p.ty();
        }
        let ctx = p.ctx().clone();
        Ok(match p.ident()? {
            "void" => LlvmVoid.ty(&ctx),
            "ppc_fp128" => LlvmPpcFp128.ty(&ctx),
            "label" => LlvmLabel.ty(&ctx),
            "metadata" => LlvmMetadata.ty(&ctx),
            "x86_amx" => LlvmX86Amx.ty(&ctx),
            "func" => LlvmFunc::read_text(p)?.ty(&ctx),
            "ptr" => LlvmPtr::read_text(p)?.ty(&ctx),
            "array" => LlvmArray::read_text(p)?.ty(&ctx),
            "byte" => LlvmByte::read_text(p)?.ty(&ctx),
            "struct" => LlvmStruct::read_text(p)?.ty(&ctx),
            "target" => LlvmTarget::read_text(p)?.ty(&ctx),
            _ => {
                p.seek(at);
                p.ty()?
            }
        })
    }

    /// [`Self::parse`] 读的写法（上游 `printPrettyLLVMType`）：llvm 不兼容的写完整
    pub(crate) fn text(ctx: &Context, t: Ty) -> String {
        let s = Printer::type_text(ctx, t);
        match s.strip_prefix("!llvm.") {
            // `ppc_fp128` 是浮点类型，同 `f32` 一样写完整
            Some(short) if Self::compatible(ctx, t) && LlvmPpcFp128::of(t, ctx).is_none() => String::from(short),
            _ => s,
        }
    }

    /// 上游 `isCompatibleType`；只写名字的结构体引用算兼容
    pub(crate) fn compatible(ctx: &Context, t: Ty) -> bool {
        match ctx.ty_data(t) {
            TypeData::Integer { signedness, .. } => *signedness == Signedness::Signless,
            TypeData::Float(k) => matches!(k, FloatKind::BF16 | FloatKind::F16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F80 | FloatKind::F128),
            TypeData::Token => true,
            TypeData::Shaped { kind, shape, .. } => *kind == ShapedKind::Vector && shape.as_ref().is_some_and(|d| d.len() == 1),
            TypeData::Extended { .. } => {
                if let Some(a) = LlvmArray::of(t, ctx) {
                    return Self::compatible(ctx, a.elem);
                }
                if let Some(s) = LlvmStruct::of(t, ctx) {
                    return s.fields.is_none_or(|f| f.iter().all(|&t| Self::compatible(ctx, t)));
                }
                if let Some(f) = LlvmFunc::of(t, ctx) {
                    return f.inputs.iter().chain(&f.result).all(|&t| Self::compatible(ctx, t));
                }
                // 别的指针类型（上游 `PtrLikeTypeInterface`）也兼容
                Self::is_llvm(ctx, t) || matches!(ctx.ty_data(t), TypeData::Extended { name, .. } if ctx.sym_str(*name) == "ptr.ptr")
            }
            _ => false,
        }
    }

    /// 是 `!llvm.*` 类型
    pub(crate) fn is_llvm(ctx: &Context, t: Ty) -> bool {
        matches!(ctx.ty_data(t), TypeData::Extended { name, .. } if ctx.sym_str(*name).starts_with("llvm."))
    }

    /// 聚合类型 `ty` 按 `pos` 一层层取下去的元素类型（MLIR 的 `getInsertExtractValueElementType`）；
    /// 不是 `!llvm.struct` / `!llvm.array` 或下标越界时为 `None`
    pub(crate) fn element_type(ctx: &Context, ty: Ty, pos: &[i64]) -> Option<Ty> {
        pos.iter().try_fold(ty, |t, &i| {
            let i = u64::try_from(i).ok()?;
            if let Some(a) = LlvmArray::of(t, ctx) {
                return (i < a.len).then_some(a.elem);
            }
            LlvmStruct::of(t, ctx)?.fields?.get(usize::try_from(i).ok()?).copied()
        })
    }
}
