//! 能算布局的 llvm 类型 [`LlvmTy`]（别名层、选指令共用）：64 位目标（LP64，RV64 与 AArch64 相同）自然对齐，同
//! `e-m:e-p:64:64-i64:64-i128:128-n32:64-S128`。llvm 的数组 / 结构体类型在 [`TypeData::Extended`] 里存的是原文
//! （`<4 x i32>`、`<(i32, ptr)>`），这里自己读。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{FloatKind, Ty, TypeData, Context};

use super::{fixed_vector, struct_layout, PtrWidth, StructLayout};

/// 能算布局的 llvm 类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LlvmTy {
    Int(u32),
    /// 半精度（`f16` / `bf16`）
    Half,
    F32,
    F64,
    Ptr,
    /// 32 位目标（RV32）的指针
    Ptr32,
    Array(u64, Box<LlvmTy>),
    Struct { packed: bool, fields: Vec<LlvmTy> },
}

impl LlvmTy {
    /// 从 IR 里的类型取；不认识的为 `None`
    pub(crate) fn of(ctx: &Context, t: Ty) -> Option<Self> {
        match ctx.ty_data(t) {
            TypeData::Integer { width, .. } => Some(Self::Int(*width)),
            &TypeData::Index => Some(Self::Int(64)),
            TypeData::Float(FloatKind::F16 | FloatKind::BF16) => Some(Self::Half),
            &TypeData::Float(mlircontext::FloatKind::F32) => Some(Self::F32),
            &TypeData::Float(mlircontext::FloatKind::F64) => Some(Self::F64),
            TypeData::Extended(e) => {
                let body = e.body.as_deref().unwrap_or("");
                match &*e.name {
                    "llvm.ptr" => Some(Self::Ptr),
                    "llvm.array" | "llvm.struct" => Self::parse(&alloc::format!("!{}{body}", e.name)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// 同 [`LlvmTy::of`]，指针宽 `P::BITS`：32 时指针为 [`LlvmTy::Ptr32`]、`index` 为 `i32`（同 `e-m:e-p:32:32-i64:64-n32-S128`）
    pub(crate) fn of_xlen<P: PtrWidth>(ctx: &Context, t: Ty) -> Option<Self> {
        match t {
            Ty::INDEX => Some(Self::Int(P::BITS)),
            _ if P::BITS == 32 => Some(Self::of(ctx, t)?.ptr32()),
            _ => Self::of(ctx, t),
        }
    }

    /// 指针都换成 [`LlvmTy::Ptr32`]
    /// 指针 `bits` 位时的布局（32 位见 [`LlvmTy::ptr32`]）
    pub(crate) fn with_ptr_bits(self, bits: u32) -> Self {
        if bits == 32 { self.ptr32() } else { self }
    }

    pub(crate) fn ptr32(self) -> Self {
        match self {
            Self::Ptr => Self::Ptr32,
            Self::Array(n, e) => Self::Array(n, Box::new(e.ptr32())),
            Self::Struct { packed, fields } => Self::Struct { packed, fields: fields.into_iter().map(Self::ptr32).collect() },
            t => t,
        }
    }

    /// 读类型原文（`i32`、`f64`、`ptr`、`!llvm.ptr`、`!llvm.array<4 x i32>`、`!llvm.struct<packed (i8, i32)>`）
    pub(crate) fn parse(s: &str) -> Option<Self> {
        let mut p = Reader { s, pos: 0 };
        let t = p.ty()?;
        p.ws();
        (p.pos == s.len()).then_some(t)
    }

    /// 标量的 llvm 类型（`Ptr32` 也是 `!llvm.ptr`，半精度一律 `f16`：只当位样式用）；聚合为 `None`
    pub(crate) fn ir(&self, ctx: &Context) -> Option<Ty> {
        let text = match self {
            Self::Int(w) => alloc::format!("i{w}"),
            Self::Half => String::from("f16"),
            Self::F32 => String::from("f32"),
            Self::F64 => String::from("f64"),
            Self::Ptr | Self::Ptr32 => String::from("!llvm.ptr"),
            Self::Array(..) | Self::Struct { .. } => return None,
        };
        Some(mlirformat::Cursor::fixed_type(ctx, &text))
    }

    /// 栈槽（`llvm.alloca` 一个元素）的（字节数，自然对齐）：[`LlvmTy`] 认得的类型，以及道宽是整字节的定长向量（SROA 分出、没能
    /// 提升的向量槽；对齐为整个向量的大小）。道不是整字节的（`i1` 掩码）内存里是压紧的，不认
    pub(crate) fn slot<P: PtrWidth>(ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        let Some((n, elem)) = fixed_vector(ctx, t) else {
            let t = Self::of_xlen::<P>(ctx, t)?;
            return Some((t.size(), t.align()));
        };
        let elem = Self::of_xlen::<P>(ctx, elem)?;
        if matches!(elem, Self::Int(w) if u64::from(w) != elem.size() * 8) {
            return None;
        }
        let size = (n * elem.size()).next_power_of_two();
        Some((size, size))
    }

    /// 占的字节数（含尾部填充）
    pub(crate) fn size(&self) -> u64 {
        match self {
            Self::Int(w) => u64::from(w.div_ceil(8)).next_power_of_two(),
            Self::Half => 2,
            Self::F32 | Self::Ptr32 => 4,
            Self::F64 | Self::Ptr => 8,
            Self::Array(n, e) => n * e.size(),
            Self::Struct { packed, fields } => Self::layout(fields, *packed).map_or(0, |l| l.size),
        }
    }

    /// 对齐（字节）
    pub(crate) fn align(&self) -> u64 {
        match self {
            Self::Int(_) | Self::Half | Self::F32 | Self::F64 | Self::Ptr | Self::Ptr32 => self.size().min(16),
            Self::Array(_, e) => e.align(),
            Self::Struct { packed, fields } => Self::layout(fields, *packed).map_or(1, |l| l.align),
        }
    }

    /// 结构体第 `i` 个字段的偏移
    pub(crate) fn field_offset(&self, i: usize) -> Option<u64> {
        let Self::Struct { packed, fields } = self else { return None };
        Self::layout(fields, *packed)?.offsets.get(i).copied()
    }

    /// 结构体的字段排布（规则在 [`struct_layout`]）
    fn layout(fields: &[Self], packed: bool) -> Option<StructLayout> {
        struct_layout(fields, packed, |f| Some((f.size(), f.align())))
    }

    /// 聚合类型里第 `i` 个元素的类型（数组任意 `i` 都是元素类型）
    pub(crate) fn element(&self, i: Option<usize>) -> Option<&Self> {
        match self {
            Self::Array(_, e) => Some(e),
            Self::Struct { fields, .. } => fields.get(i?),
            _ => None,
        }
    }
}

/// 类型原文的读取器
struct Reader<'s> {
    s: &'s str,
    pos: usize,
}

impl Reader<'_> {
    fn ws(&mut self) {
        let rest = &self.s[self.pos..];
        self.pos += rest.len() - rest.trim_start().len();
    }

    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        if self.s[self.pos..].starts_with(t) {
            self.pos += t.len();
            true
        } else {
            false
        }
    }

    fn number(&mut self) -> Option<u64> {
        self.ws();
        let rest = &self.s[self.pos..];
        let n = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let v = rest[..n].parse().ok()?;
        self.pos += n;
        Some(v)
    }

    fn ty(&mut self) -> Option<LlvmTy> {
        if self.eat("!llvm.ptr") || self.eat("ptr") {
            // 地址空间 `<1>` 不影响布局
            if self.eat("<") {
                self.number()?;
                self.eat(">").then_some(())?;
            }
            return Some(LlvmTy::Ptr);
        }
        if self.eat("!llvm.array<") || self.eat("array<") {
            let n = self.number()?;
            self.eat("x").then_some(())?;
            let e = self.ty()?;
            self.eat(">").then_some(())?;
            return Some(LlvmTy::Array(n, Box::new(e)));
        }
        if self.eat("!llvm.struct<") || self.eat("struct<") {
            // 有名字的结构体：`"struct.Node", (…)`（指针不带类型，不会自己引用自己）
            if self.eat("\"") {
                let end = self.s[self.pos..].find('"')?;
                self.pos += end + 1;
                self.eat(",").then_some(())?;
            }
            let packed = self.eat("packed");
            self.eat("(").then_some(())?;
            let mut fields = Vec::new();
            if !self.eat(")") {
                loop {
                    fields.push(self.ty()?);
                    if self.eat(")") {
                        break;
                    }
                    self.eat(",").then_some(())?;
                }
            }
            self.eat(">").then_some(())?;
            return Some(LlvmTy::Struct { packed, fields });
        }
        if self.eat("f16") || self.eat("bf16") {
            return Some(LlvmTy::Half);
        }
        if self.eat("f32") {
            return Some(LlvmTy::F32);
        }
        if self.eat("f64") {
            return Some(LlvmTy::F64);
        }
        if self.eat("i") {
            return Some(LlvmTy::Int(u32::try_from(self.number()?).ok()?));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        let s = LlvmTy::parse("!llvm.struct<(i8, i32, ptr, i16)>").unwrap();
        assert_eq!((s.size(), s.align()), (24, 8));
        assert_eq!((s.field_offset(1), s.field_offset(2), s.field_offset(3)), (Some(4), Some(8), Some(16)));
        let p = LlvmTy::parse("!llvm.struct<packed (i8, i32)>").unwrap();
        assert_eq!((p.size(), p.field_offset(1)), (5, Some(1)));
        let a = LlvmTy::parse("!llvm.array<3 x !llvm.struct<(i32, f64)>>").unwrap();
        assert_eq!((a.size(), a.align()), (48, 8));
        assert_eq!(LlvmTy::parse("i1").unwrap().size(), 1);
        assert_eq!(LlvmTy::parse("i24").unwrap().size(), 4);
        assert_eq!(LlvmTy::parse("array<4 x ptr>").unwrap().size(), 32);
        assert!(LlvmTy::parse("vector<4xf32>").is_none());
    }
}
