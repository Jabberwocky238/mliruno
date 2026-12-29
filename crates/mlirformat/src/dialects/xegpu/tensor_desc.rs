//! `!xegpu.tensor_desc<..>` 的结构化读法（上游 `TensorDescType`）：类型在 mlircontext 里只是方言类型（名字 + 尖括号正文），
//! 正文的含义只有 xegpu 方言知道，读写正文的逻辑放在这里。
//!
//! 打印同上游 `TensorDescType::print`：`<` 各维（动态维为 `?`）后跟 `x`，元素类型；encoding（`#xegpu.block_tdesc_attr<..>`，
//! `struct(params)`、默认值不写）全是默认值时不写；有布局时最后写布局；`>`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Dim, Interners, Ty, TypeData};

use super::DistributeLayout;
use crate::text::split_top;

/// `!xegpu.tensor_desc<形状x元素, #xegpu.block_tdesc_attr<..>, 布局>`
#[derive(Clone, Debug, PartialEq)]
pub struct TensorDesc {
    /// 各维；动态维为 [`Dim::DYNAMIC`]
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// `memory_space = slm`（缺省 `global`）
    pub slm: bool,
    /// `array_length`（缺省 1）
    pub array_length: i64,
    /// `boundary_check`（缺省 `true`）
    pub boundary_check: bool,
    pub layout: Option<DistributeLayout>,
}

impl TensorDesc {
    /// 类型是 `!xegpu.tensor_desc` 时读出来；写法不认识时为 `None`
    pub fn of(ty: Ty, itn: &Interners) -> Option<Self> {
        let TypeData::Extended { name, body, .. } = itn.ty_data(ty) else { return None };
        if itn.sym_str(*name) != "xegpu.tensor_desc" {
            return None;
        }
        let body = itn.sym_str((*body)?).trim().strip_prefix('<')?.strip_suffix('>')?;
        let mut parts = Vec::new();
        let mut rest = body;
        while let Some((a, b)) = split_top(rest) {
            parts.push(a.trim());
            rest = b;
        }
        parts.push(rest.trim());
        let (head, attrs) = parts.split_first()?;
        let mut shape = Vec::new();
        let mut s = *head;
        loop {
            let n = s.bytes().take_while(|c| c.is_ascii_digit() || *c == b'?').count();
            if n == 0 || s.as_bytes().get(n) != Some(&b'x') {
                break;
            }
            shape.push(if &s[..n] == "?" { Dim::DYNAMIC } else { s[..n].parse().ok()? });
            s = &s[n + 1..];
        }
        let elem = crate::text::parse_type(itn, s).ok()?;
        let mut desc = Self { shape, elem, slm: false, array_length: 1, boundary_check: true, layout: None };
        for p in attrs {
            if let Some(b) = p.strip_prefix("#xegpu.block_tdesc_attr<").and_then(|b| b.strip_suffix('>')) {
                desc.block_attr(b)?;
            } else {
                desc.layout = Some(DistributeLayout::parse(p)?);
            }
        }
        Some(desc)
    }

    /// `#xegpu.block_tdesc_attr<..>` 的各项
    fn block_attr(&mut self, body: &str) -> Option<()> {
        let mut rest = body.trim();
        while !rest.is_empty() {
            let (item, after) = split_top(rest).unwrap_or((rest, ""));
            let (k, v) = item.split_once('=')?;
            let v = v.trim();
            match k.trim() {
                "memory_space" => {
                    self.slm = match v {
                        "slm" => true,
                        "global" => false,
                        _ => return None,
                    }
                }
                // 整数可带类型后缀（`2 : i64`）
                "array_length" => self.array_length = v.split(':').next()?.trim().parse().ok()?,
                "boundary_check" => {
                    self.boundary_check = match v {
                        "true" => true,
                        "false" => false,
                        _ => return None,
                    }
                }
                _ => return None,
            }
            rest = after.trim();
        }
        Some(())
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
        let mut enc = Vec::new();
        if self.slm {
            enc.push(String::from("memory_space = slm"));
        }
        if self.array_length != 1 {
            enc.push(format!("array_length = {} : i64", self.array_length));
        }
        if !self.boundary_check {
            enc.push(String::from("boundary_check = false"));
        }
        if !enc.is_empty() {
            body.push_str(&format!(", #xegpu.block_tdesc_attr<{}>", enc.join(", ")));
        }
        if let Some(l) = &self.layout {
            body.push_str(&format!(", {}", l.text()));
        }
        body.push('>');
        itn.ty(TypeData::Extended { name: itn.sym("xegpu.tensor_desc"), body: Some(itn.sym(&body)), params: Default::default() })
    }

    /// 元素位宽（`index` 为 64）
    pub fn elem_bits(&self, itn: &Interners) -> Option<u32> {
        crate::Shaped::bit_width_of(self.elem, itn)
    }

    /// 换成 `bits` 位整数元素
    pub fn with_int_elem(mut self, bits: u32, itn: &Interners) -> Self {
        self.elem = itn.ty(TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: bits });
        self
    }
}
