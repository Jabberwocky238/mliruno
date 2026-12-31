//! llvm 方言的类型（上游 `LLVMTypes.td`、`LLVMTypeSyntax.cpp`）。类型里的 llvm 类型省掉 `!llvm.` 前缀：`!llvm.array<2 x ptr>`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, FloatKind, ShapedKind, Signedness, Ty, TypeData, TypeTrait};

use crate::{Cursor, ParseError, Printer};
use crate::traits::LlvmTy;

mod layout;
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

pub use layout::{DataLayout, LlvmLayout, MlirDefaultLayout, StructLayout};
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

/// 类型的 `format` 里 llvm 自己的指令
impl Cursor<'_, '_> {
    /// llvm 类型里的类型，见 [`LlvmTy::parse`]
    pub(crate) fn llvm_type(&mut self) -> Result<Ty, ParseError> {
        LlvmTy::parse(self)
    }

    /// 函数的结果；`void` 为 `None`
    pub(crate) fn llvm_result(&mut self) -> Result<Option<Ty>, ParseError> {
        let t = LlvmTy::parse(self)?;
        Ok(LlvmVoid::of(t, self.ctx()).is_none().then_some(t))
    }

    /// 函数的参数 `(T, ..)`，第二项：以 `...` 结尾
    pub(crate) fn llvm_args(&mut self) -> Result<(Vec<Ty>, bool), ParseError> {
        self.expect("(")?;
        let mut variadic = false;
        let inputs = self.until_close(|p| {
            if variadic {
                return p.err("expected ')'");
            }
            variadic = p.eat("...");
            if variadic { Ok(None) } else { LlvmTy::parse(p).map(Some) }
        })?;
        self.expect(")")?;
        Ok((inputs.into_iter().flatten().collect(), variadic))
    }

    /// target 类型的参数 `, T, .., 1, ..`：类型都在整数前面
    pub(crate) fn llvm_params(&mut self) -> Result<(Vec<Ty>, Vec<u32>), ParseError> {
        let (mut types, mut ints) = (Vec::new(), Vec::new());
        while self.eat(",") {
            self.ws();
            if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                ints.push(self.number()?);
            } else if ints.is_empty() {
                types.push(LlvmTy::parse(self)?);
            } else {
                return self.err("expected integer parameter");
            }
        }
        Ok((types, ints))
    }

    /// 结构体名字之后的部分：`packed`、`opaque`、字段。有名字时可以什么都没有（对自己的引用）
    pub(crate) fn llvm_body(&mut self, name: &Option<String>) -> Result<(bool, bool, Option<Vec<Ty>>), ParseError> {
        if name.is_some() {
            if self.at(b'>') {
                return Ok((false, false, None));
            }
            self.expect(",")?;
            if self.eat_kw("opaque") {
                return Ok((false, true, None));
            }
        }
        let packed = self.eat_kw("packed");
        self.expect("(")?;
        Ok((packed, false, Some(self.list(")", LlvmTy::parse)?)))
    }
}

impl Printer<'_> {
    pub(crate) fn llvm_type(ctx: &Context, t: &Ty) -> String {
        LlvmTy::text(ctx, *t)
    }

    pub(crate) fn llvm_result(ctx: &Context, t: &Option<Ty>) -> String {
        t.map_or_else(|| String::from("void"), |t| LlvmTy::text(ctx, t))
    }

    pub(crate) fn llvm_args(ctx: &Context, inputs: &[Ty], variadic: &bool) -> String {
        let args: Vec<String> = inputs.iter().map(|&t| LlvmTy::text(ctx, t)).chain(variadic.then(|| String::from("..."))).collect();
        format!("({})", args.join(", "))
    }

    pub(crate) fn llvm_params(ctx: &Context, types: &[Ty], ints: &[u32]) -> String {
        types.iter().map(|&t| format!(", {}", LlvmTy::text(ctx, t))).chain(ints.iter().map(|n| format!(", {n}"))).collect()
    }

    pub(crate) fn llvm_body(ctx: &Context, packed: &bool, opaque: &bool, fields: &Option<Vec<Ty>>, name: &Option<String>) -> String {
        let sep = if name.is_some() { ", " } else { "" };
        if *opaque {
            return format!("{sep}opaque");
        }
        let Some(fields) = fields else { return String::new() };
        // 字段里对自己的引用与自己一样兼容或不兼容
        let me = |t: Ty| name.is_some() && LlvmStruct::of(t, ctx).is_some_and(|s| s.name == *name && s.fields.is_none() && !s.opaque);
        let ok = fields.iter().all(|&t| LlvmTy::compatible(ctx, t));
        let show = |&t: &Ty| if !ok && me(t) { Printer::ty(ctx, t) } else { LlvmTy::text(ctx, t) };
        let fields: Vec<String> = fields.iter().map(show).collect();
        format!("{sep}{}({})", if *packed { "packed " } else { "" }, fields.join(", "))
    }
}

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
        let s = Printer::ty(ctx, t);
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
