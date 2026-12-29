use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty, TypeTrait};

use crate::{Cursor, ParseError, Printer, mlir};
use crate::traits::LlvmTy;

/// `!llvm.struct<["name",] [packed] (T, ..)>`
#[mlir::ty("llvm.struct")]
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
