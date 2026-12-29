//! llvm 方言的类型（上游 `LLVMTypes.td`、`LLVMTypeSyntax.cpp`）。类型里的 llvm 类型省掉 `!llvm.` 前缀：`!llvm.array<2 x ptr>`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, FloatKind, ShapedKind, Signedness, Ty, TypeData, TypeTrait};

use crate::traits::LlvmTy;
use crate::{Cursor, ParseError, Printer, mlir};

/// `!llvm.void`
#[mlir::ty("llvm.void")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmVoid;

/// `!llvm.label`
#[mlir::ty("llvm.label")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmLabel;

/// `!llvm.metadata`
#[mlir::ty("llvm.metadata")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmMetadata;

/// `!llvm.ppc_fp128`
#[mlir::ty("llvm.ppc_fp128")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmPpcFp128;

/// `!llvm.x86_amx`
#[mlir::ty("llvm.x86_amx")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmX86Amx;

/// `!llvm.byte<8>`
#[mlir::ty(
    "llvm.byte",
    format = "`<` $width `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmByte {
    pub width: u32,
}

/// `!llvm.ptr` / `!llvm.ptr<N>`
#[mlir::ty(
    "llvm.ptr",
    format = "(`<` $space^ `>`)?"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmPtr {
    /// 地址空间；没写为 0
    #[param(default)]
    pub space: u32,
}

/// `!llvm.array<len x elem>`
#[mlir::ty(
    "llvm.array",
    format = custom
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmArray {
    pub len: u64,
    pub elem: Ty,
}

impl LlvmArray {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let len = p.number()?;
        p.expect("x")?;
        let elem = LlvmTy::parse(p)?;
        p.expect(">")?;
        Ok(Self { len, elem })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{} x {}>", self.len, LlvmTy::text(ctx, self.elem)));
    }
}

/// `!llvm.func<ret (args, ...)>`
#[mlir::ty(
    "llvm.func",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlvmFunc {
    pub inputs: Vec<Ty>,
    /// 写成 `void` 的为 `None`
    pub result: Option<Ty>,
    pub variadic: bool,
}

impl LlvmFunc {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let result = LlvmTy::parse(p)?;
        let result = LlvmVoid::of(result, p.ctx()).is_none().then_some(result);
        p.expect("(")?;
        let (mut inputs, mut variadic) = (Vec::new(), false);
        if !p.eat(")") {
            loop {
                if p.eat("...") {
                    variadic = true;
                    p.expect(")")?;
                    break;
                }
                inputs.push(LlvmTy::parse(p)?);
                if !p.eat(",") {
                    p.expect(")")?;
                    break;
                }
            }
        }
        p.expect(">")?;
        Ok(Self { inputs, result, variadic })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        let mut args: Vec<String> = self.inputs.iter().map(|&t| LlvmTy::text(ctx, t)).collect();
        if self.variadic {
            args.push(String::from("..."));
        }
        let ret = self.result.map_or_else(|| String::from("void"), |t| LlvmTy::text(ctx, t));
        out.push_str(&format!("<{ret} ({})>", args.join(", ")));
    }
}

/// `!llvm.struct<["name",] [packed] (T, ..)>`
#[mlir::ty(
    "llvm.struct",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LlvmStruct {
    /// 具名结构体的名字；字面结构体为 `None`
    pub name: Option<String>,
    pub packed: bool,
    /// 具名结构体写的是 `opaque`（没有字段）
    pub opaque: bool,
    /// 字段类型；`opaque`、只写名字的引用（在自己的字段里）为 `None`
    pub fields: Option<Vec<Ty>>,
}

impl LlvmStruct {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        p.ws();
        let mut s = Self::default();
        if p.peek() == Some(b'"') {
            s.name = Some(p.string()?);
            if p.eat(">") {
                return Ok(s);
            }
            p.expect(",")?;
            if p.eat_kw("opaque") {
                s.opaque = true;
                p.expect(">")?;
                return Ok(s);
            }
        }
        s.packed = p.eat_kw("packed");
        p.expect("(")?;
        s.fields = Some(p.list(")", LlvmTy::parse)?);
        p.expect(">")?;
        Ok(s)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push('<');
        if let Some(n) = &self.name {
            out.push_str(&Printer::quoted(n));
            if self.opaque || self.fields.is_some() {
                out.push_str(", ");
            }
        }
        if self.opaque {
            out.push_str("opaque");
        }
        if let Some(fields) = &self.fields {
            // 字段里对自己的引用与自己一样兼容或不兼容
            let me = |t: Ty| self.name.is_some() && Self::of(t, ctx).is_some_and(|s| s.name == self.name && s.fields.is_none() && !s.opaque);
            let ok = fields.iter().all(|&t| LlvmTy::compatible(ctx, t));
            let show = |&t: &Ty| if !ok && me(t) { Printer::type_text(ctx, t) } else { LlvmTy::text(ctx, t) };
            let fields: Vec<String> = fields.iter().map(show).collect();
            out.push_str(&format!("{}({})", if self.packed { "packed " } else { "" }, fields.join(", ")));
        }
        out.push('>');
    }
}

/// target 扩展类型 `!llvm.target<"spirv.Image", void, 1, 0>`
#[mlir::ty(
    "llvm.target",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlvmTarget {
    pub name: String,
    pub types: Vec<Ty>,
    pub ints: Vec<u32>,
}

impl LlvmTarget {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut t = Self { name: p.string()?, types: Vec::new(), ints: Vec::new() };
        while p.eat(",") {
            p.ws();
            // 类型都在整数前面
            if p.peek().is_some_and(|c| c.is_ascii_digit()) {
                t.ints.push(p.number()?);
            } else if t.ints.is_empty() {
                t.types.push(LlvmTy::parse(p)?);
            } else {
                return p.err("expected integer parameter");
            }
        }
        p.expect(">")?;
        Ok(t)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}", Printer::quoted(&self.name)));
        self.types.iter().for_each(|&t| out.push_str(&format!(", {}", LlvmTy::text(ctx, t))));
        self.ints.iter().for_each(|n| out.push_str(&format!(", {n}")));
        out.push('>');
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
