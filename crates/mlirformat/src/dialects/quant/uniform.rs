//! `!quant.uniform<..>` 的结构化读法（上游 `UniformQuantizedType` 一族）：类型在 mlircontext 里只是方言类型（名字 + 尖括号正文），
//! 正文的含义只有 quant 方言知道，读正文的逻辑放在这里，pass 不各写一份

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Signedness, Ty, TypeData};

use crate::text::split_top;

/// 量化参数的排布
pub enum QuantParams {
    /// 每层：一对 scale / zero point
    Layer(String, i64),
    /// 每通道：通道轴，各通道的 scale / zero point
    Axis(usize, Vec<(String, i64)>),
    /// sub-channel：各维的块大小（维, 块大小），scale / zero point 张量的形状与元素
    Sub(Vec<(usize, i64)>, Vec<i64>, Vec<(String, i64)>),
}

/// `!quant.uniform<..>`（上游 `UniformQuantizedType` 一族）
pub struct UniformQuantized {
    pub signed: bool,
    pub width: u32,
    /// 存储类型显式写了范围时的 (min, max)
    pub bounds: Option<(i64, i64)>,
    pub expressed: Ty,
    pub params: QuantParams,
}

impl UniformQuantized {
    /// 读 `!quant.uniform<..>`；不是这种类型、或写法不认识时为 `None`
    pub fn of(t: Ty, itn: &Interners) -> Option<Self> {
        let TypeData::Extended { name, body, .. } = itn.ty_data(t) else { return None };
        if itn.sym_str(*name) != "quant.uniform" {
            return None;
        }
        let inner = itn.sym_str((*body)?).strip_prefix('<')?.strip_suffix('>')?.trim();
        let (head, params) = split_top(inner)?;
        let end = head.find([':', '<'])?;
        let (storage, mut rest) = head.split_at(end);
        let signed = storage.starts_with('i');
        if !signed && !storage.starts_with('u') {
            return None;
        }
        let width: u32 = storage[1..].parse().ok()?;
        let mut bounds = None;
        if let Some(r) = rest.strip_prefix('<') {
            let (b, after) = r.split_once('>')?;
            let (lo, hi) = b.split_once(':')?;
            bounds = Some((lo.trim().parse().ok()?, hi.trim().parse().ok()?));
            rest = after;
        }
        let rest = rest.strip_prefix(':')?.trim();
        let params = params.trim();
        let (expressed, params) = if let Some((ex, blocks)) = rest.split_once(":{") {
            let blocks = blocks.strip_suffix('}')?;
            // 块列表可以为空（`{}`）：上游照样读入，再由 verify 报秩不对
            let blocks = if blocks.trim().is_empty() {
                Vec::new()
            } else {
                blocks.split(',').map(|b| b.split_once(':').and_then(|(d, s)| Some((d.trim().parse().ok()?, s.trim().parse().ok()?)))).collect::<Option<Vec<_>>>()?
            };
            let mut shape = Vec::new();
            let mut leaves = Vec::new();
            nested(params, 0, &mut shape, &mut leaves)?;
            (ex, QuantParams::Sub(blocks, shape, leaves.into_iter().map(param).collect::<Option<_>>()?))
        } else if let Some(list) = params.strip_prefix('{') {
            let (ex, axis) = rest.rsplit_once(':')?;
            let ps = list.strip_suffix('}')?.split(',').map(param).collect::<Option<Vec<_>>>()?;
            (ex, QuantParams::Axis(axis.trim().parse().ok()?, ps))
        } else {
            let (s, z) = param(params)?;
            (rest, QuantParams::Layer(s, z))
        };
        // 表达类型是浮点（上游 `UniformQuantizedType::verifyInvariants`：expressed type must be floating point）
        let expressed = crate::text::parse_type(itn, expressed.trim()).ok().filter(|t| matches!(itn.ty_data(*t), TypeData::Float(_)))?;
        Some(Self { signed, width, bounds, expressed, params })
    }

    /// 存储类型（无符号的也是无符号性不定的整数）
    pub fn storage(&self, itn: &Interners) -> Ty {
        itn.ty(TypeData::Integer { signedness: Signedness::Signless, width: self.width })
    }
}

/// `{..}` 嵌套的参数表：形状记进 `shape`（每层一维），叶子记进 `leaves`
fn nested<'s>(s: &'s str, depth: usize, shape: &mut Vec<i64>, leaves: &mut Vec<&'s str>) -> Option<()> {
    let s = s.trim();
    let Some(inner) = s.strip_prefix('{') else {
        leaves.push(s);
        return Some(());
    };
    let inner = inner.strip_suffix('}')?;
    let mut parts = Vec::new();
    let mut rest = inner;
    while let Some((a, b)) = split_top(rest) {
        parts.push(a);
        rest = b;
    }
    parts.push(rest);
    let n = parts.len() as i64;
    match shape.get(depth) {
        Some(&k) if k != n => return None,
        Some(_) => {}
        None => shape.push(n),
    }
    for p in parts {
        nested(p, depth + 1, shape, leaves)?;
    }
    Some(())
}

/// `scale[:zero_point]`
fn param(p: &str) -> Option<(String, i64)> {
    match p.trim().split_once(':') {
        Some((s, z)) => Some((String::from(s.trim()), z.trim().parse().ok()?)),
        None => Some((String::from(p.trim()), 0)),
    }
}
