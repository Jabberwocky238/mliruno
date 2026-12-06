//! llvm 类型在 RV64 上的布局（自然对齐，同 `e-m:e-p:64:64-i64:64-i128:128-n32:64-S128`）：
//! 大小、对齐、结构体字段偏移，供 `getelementptr` 算偏移。不是 pass。
//!
//! llvm 的数组 / 结构体类型在 [`Type::Extended`] 里存的是原文（`<4 x i32>`、`<(i32, ptr)>`），这里自己读。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{FloatKind, Type};

/// 能算布局的 llvm 类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Ty {
    Int(u32),
    F32,
    F64,
    Ptr,
    Array(u64, Box<Ty>),
    Struct { packed: bool, fields: Vec<Ty> },
}

impl Ty {
    /// 从 IR 里的类型取；不认识的为 `None`
    pub(super) fn of(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Integer { width, .. } => Some(Self::Int(*width)),
            Type::Index => Some(Self::Int(64)),
            Type::Float(FloatKind::F32) => Some(Self::F32),
            Type::Float(FloatKind::F64) => Some(Self::F64),
            Type::Extended(e) => {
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

    /// 读类型原文（`i32`、`f64`、`ptr`、`!llvm.ptr`、`!llvm.array<4 x i32>`、`!llvm.struct<packed (i8, i32)>`）
    pub(super) fn parse(s: &str) -> Option<Self> {
        let mut p = Reader { s, pos: 0 };
        let t = p.ty()?;
        p.ws();
        (p.pos == s.len()).then_some(t)
    }

    /// 占的字节数（含尾部填充）
    pub(super) fn size(&self) -> u64 {
        match self {
            Self::Int(w) => u64::from(w.div_ceil(8)).next_power_of_two(),
            Self::F32 => 4,
            Self::F64 | Self::Ptr => 8,
            Self::Array(n, e) => n * e.size(),
            Self::Struct { packed, fields } => {
                let mut off = 0;
                for f in fields {
                    off = align_to(off, if *packed { 1 } else { f.align() }) + f.size();
                }
                align_to(off, self.align())
            }
        }
    }

    /// 对齐（字节）
    pub(super) fn align(&self) -> u64 {
        match self {
            Self::Int(_) | Self::F32 | Self::F64 | Self::Ptr => self.size().min(16),
            Self::Array(_, e) => e.align(),
            Self::Struct { packed: true, .. } => 1,
            Self::Struct { fields, .. } => fields.iter().map(Self::align).max().unwrap_or(1),
        }
    }

    /// 结构体第 `i` 个字段的偏移
    pub(super) fn field_offset(&self, i: usize) -> Option<u64> {
        let Self::Struct { packed, fields } = self else { return None };
        let mut off = 0;
        for (k, f) in fields.iter().enumerate() {
            off = align_to(off, if *packed { 1 } else { f.align() });
            if k == i {
                return Some(off);
            }
            off += f.size();
        }
        None
    }

    /// 聚合类型里第 `i` 个元素的类型（数组任意 `i` 都是元素类型）
    pub(super) fn element(&self, i: Option<usize>) -> Option<&Self> {
        match self {
            Self::Array(_, e) => Some(e),
            Self::Struct { fields, .. } => fields.get(i?),
            _ => None,
        }
    }
}

fn align_to(x: u64, a: u64) -> u64 {
    x.div_ceil(a) * a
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

    fn ty(&mut self) -> Option<Ty> {
        if self.eat("!llvm.ptr") || self.eat("ptr") {
            // 地址空间 `<1>` 不影响布局
            if self.eat("<") {
                self.number()?;
                self.eat(">").then_some(())?;
            }
            return Some(Ty::Ptr);
        }
        if self.eat("!llvm.array<") || self.eat("array<") {
            let n = self.number()?;
            self.eat("x").then_some(())?;
            let e = self.ty()?;
            self.eat(">").then_some(())?;
            return Some(Ty::Array(n, Box::new(e)));
        }
        if self.eat("!llvm.struct<") || self.eat("struct<") {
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
            return Some(Ty::Struct { packed, fields });
        }
        if self.eat("f32") {
            return Some(Ty::F32);
        }
        if self.eat("f64") {
            return Some(Ty::F64);
        }
        if self.eat("i") {
            return Some(Ty::Int(u32::try_from(self.number()?).ok()?));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        let s = Ty::parse("!llvm.struct<(i8, i32, ptr, i16)>").unwrap();
        assert_eq!((s.size(), s.align()), (24, 8));
        assert_eq!((s.field_offset(1), s.field_offset(2), s.field_offset(3)), (Some(4), Some(8), Some(16)));
        let p = Ty::parse("!llvm.struct<packed (i8, i32)>").unwrap();
        assert_eq!((p.size(), p.field_offset(1)), (5, Some(1)));
        let a = Ty::parse("!llvm.array<3 x !llvm.struct<(i32, f64)>>").unwrap();
        assert_eq!((a.size(), a.align()), (48, 8));
        assert_eq!(Ty::parse("i1").unwrap().size(), 1);
        assert_eq!(Ty::parse("i24").unwrap().size(), 4);
        assert_eq!(Ty::parse("array<4 x ptr>").unwrap().size(), 32);
        assert!(Ty::parse("vector<4xf32>").is_none());
    }
}
