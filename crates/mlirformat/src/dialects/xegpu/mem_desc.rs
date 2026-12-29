//! `!xegpu.mem_desc<..>` 的结构化读法（上游 `MemDescType` 与 `MemLayoutAttr`）：类型在 mlircontext 里只是方言类型
//! （名字 + 尖括号正文），正文的含义只有 xegpu 方言知道，读写正文的逻辑放在这里。
//!
//! 打印同上游 `MemDescType::print`：`<` 各维（动态 `?`）用 `x` 连、再 `x` 元素类型；有 `mem_layout` 时写
//! `, #xegpu.mem_layout<键 = 值, ..>`（`MemLayoutAttr::print`：按书写顺序）；`>`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, Interners, Ty, TypeData};

use crate::text::split_top;

/// `!xegpu.mem_desc<形状x元素, #xegpu.mem_layout<..>>`
#[derive(Clone, Debug, PartialEq)]
pub struct MemDesc {
    /// 各维；动态维为 [`Dim::DYNAMIC`]
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// `#xegpu.mem_layout<..>` 的各项（名字，值），按书写顺序
    pub mem_layout: Option<Vec<(String, Attribute<'static>)>>,
}

impl MemDesc {
    /// 类型是 `!xegpu.mem_desc` 时读出来；写法不认识时为 `None`
    pub fn of(ty: Ty, itn: &Interners) -> Option<Self> {
        let TypeData::Extended { name, body, .. } = itn.ty_data(ty) else { return None };
        if itn.sym_str(*name) != "xegpu.mem_desc" {
            return None;
        }
        let body = itn.sym_str((*body)?).trim().strip_prefix('<')?.strip_suffix('>')?;
        let (head, layout) = match split_top(body) {
            Some((h, l)) => (h.trim(), Some(l.trim())),
            None => (body.trim(), None),
        };
        let mut shape = Vec::new();
        let mut s = head;
        loop {
            let n = s.bytes().take_while(|c| c.is_ascii_digit() || *c == b'?').count();
            if n == 0 || s.as_bytes().get(n) != Some(&b'x') {
                break;
            }
            shape.push(if &s[..n] == "?" { Dim::DYNAMIC } else { s[..n].parse().ok()? });
            s = &s[n + 1..];
        }
        let elem = crate::text::parse_type(itn, s).ok()?;
        let mem_layout = match layout {
            Some(l) => Some(Self::layout_items(itn, l.strip_prefix("#xegpu.mem_layout<")?.strip_suffix('>')?)?),
            None => None,
        };
        Some(Self { shape, elem, mem_layout })
    }

    /// `键 = 值, ..`
    fn layout_items(itn: &Interners, body: &str) -> Option<Vec<(String, Attribute<'static>)>> {
        let mut out = Vec::new();
        let mut rest = body.trim();
        while !rest.is_empty() {
            let (item, after) = split_top(rest).unwrap_or((rest, ""));
            let (k, v) = item.split_once('=')?;
            out.push((String::from(k.trim()), crate::text::parse_attr(itn, v.trim()).ok()?));
            rest = after.trim();
        }
        Some(out)
    }

    /// `mem_layout` 里某项的整数数组（`stride`、`block`）
    pub fn layout_ints(&self, key: &str) -> Option<Vec<i64>> {
        self.mem_layout.as_ref()?.iter().find(|(k, _)| k == key)?.1.ints()
    }

    /// 写成类型
    pub fn ty(&self, itn: &Interners) -> Ty {
        let mut body = String::from("<");
        for &d in &self.shape {
            if d == Dim::DYNAMIC {
                body.push('?');
            } else {
                body.push_str(&format!("{d}"));
            }
            body.push('x');
        }
        body.push_str(&crate::Printer::type_text(itn, self.elem));
        if let Some(items) = &self.mem_layout {
            let xs: Vec<String> = items.iter().map(|(k, v)| format!("{k} = {v}")).collect();
            body.push_str(&format!(", #xegpu.mem_layout<{}>", xs.join(", ")));
        }
        body.push('>');
        itn.ty(TypeData::Extended { name: itn.sym("xegpu.mem_desc"), body: Some(itn.sym(&body)), params: Default::default() })
    }
}
