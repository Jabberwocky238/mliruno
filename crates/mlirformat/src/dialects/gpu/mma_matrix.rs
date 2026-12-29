//! `!gpu.mma_matrix<形状x元素, "AOp" | "BOp" | "COp">` 的结构化读法（上游 `MMAMatrixType`）：类型在 mlircontext 里只是
//! 方言类型（名字 + 尖括号正文），正文的含义只有 gpu 方言知道，读正文的逻辑放在这里。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Ty, TypeData};

use crate::text::{parse_type, split_top};

/// `!gpu.mma_matrix<..>`
pub struct MmaMatrix {
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// 操作数种类（`AOp` / `BOp` / `COp`，去掉引号）
    pub operand: String,
}

impl MmaMatrix {
    /// 类型是 `!gpu.mma_matrix` 时读出来；写法不认识时为 `None`
    pub fn of(ty: Ty, itn: &Interners) -> Option<Self> {
        let TypeData::Extended { name, body, .. } = itn.ty_data(ty) else { return None };
        if itn.sym_str(*name) != "gpu.mma_matrix" {
            return None;
        }
        let (head, op) = split_top(itn.sym_str((*body)?).strip_prefix('<')?.strip_suffix('>')?)?;
        let mut shape = Vec::new();
        let mut s = head.trim();
        loop {
            let n = s.bytes().take_while(u8::is_ascii_digit).count();
            if n == 0 || s.as_bytes().get(n) != Some(&b'x') {
                break;
            }
            shape.push(s[..n].parse().ok()?);
            s = &s[n + 1..];
        }
        let elem = parse_type(itn, s).ok()?;
        let operand = String::from(op.trim().strip_prefix('"')?.strip_suffix('"')?);
        Some(Self { shape, elem, operand })
    }
}
