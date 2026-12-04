use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Invalid, ShapedKind, VerifyCx};
use crate::{Attribute, Parser, Type};

keywords! {
    enum LayoutKey {
        SgLayout = "sg_layout",
        SgData = "sg_data",
        InstData = "inst_data",
        LaneLayout = "lane_layout",
        LaneData = "lane_data",
        Order = "order",
    }
}

keywords! {
    enum AttrKind {
        Layout = "layout",
        BlockTdesc = "block_tdesc_attr",
    }
}

#[derive(Default)]
struct Layout {
    sg_layout: Option<Vec<i64>>,
    sg_data: Option<Vec<i64>>,
    inst_data: Option<Vec<i64>>,
    lane_layout: Option<Vec<i64>>,
    lane_data: Option<Vec<i64>>,
    order: Option<Vec<i64>>,
}

impl Layout {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    fn read(opt: &MlirOpt, body: &str) -> Result<Self, String> {
        let mut p = Parser::new(body, opt);
        let mut l = Layout::default();
        let r: crate::R<()> = (|| {
            p.expect("<")?;
            loop {
                let key = p.ident()?;
                let Ok(key) = LayoutKey::try_from(key) else { return p.err(alloc::format!("unknown layout parameter `{key}`")) };
                p.expect("=")?;
                p.expect("[")?;
                let mut xs = Vec::new();
                if !p.eat("]") {
                    loop {
                        let neg = p.eat("-");
                        let n: i64 = p.number()?;
                        xs.push(if neg { -n } else { n });
                        if !p.eat(",") {
                            break;
                        }
                    }
                    p.expect("]")?;
                }
                let slot = match key {
                    LayoutKey::SgLayout => &mut l.sg_layout,
                    LayoutKey::SgData => &mut l.sg_data,
                    LayoutKey::InstData => &mut l.inst_data,
                    LayoutKey::LaneLayout => &mut l.lane_layout,
                    LayoutKey::LaneData => &mut l.lane_data,
                    LayoutKey::Order => &mut l.order,
                };
                *slot = Some(xs);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(">")?;
            p.ws();
            if p.rest().is_empty() { Ok(()) } else { p.err("expected end of the attribute") }
        })();
        r.map(|()| l).map_err(|e| e.placed(body).to_string())
    }

    fn verify(&self) -> Result<(), String> {
        let len = |x: &Option<Vec<i64>>| x.as_ref().map(Vec::len);
        let (sl, sd, id, ll, ld, or) = (len(&self.sg_layout), len(&self.sg_data), len(&self.inst_data), len(&self.lane_layout), len(&self.lane_data), len(&self.order));
        let differ = |a: Option<usize>, b: Option<usize>| a.zip(b).is_some_and(|(a, b)| a != b);
        let why = match () {
            _ if sl.is_none() && id.is_none() && ll.is_none() => "expected at least one of sg_layout, inst_data or lane_layout",
            _ if differ(sl, id) => "expected sg_layout and inst_data to have the same rank",
            _ if differ(sl, ll) => "expected sg_layout and lane_layout to have the same rank",
            _ if differ(id, ll) => "expected inst_data and lane_layout to have the same rank",
            _ if sl.is_some() != sd.is_some() => "sg_layout and sg_data must be used together",
            _ if differ(sd, sl) => "expected sg_data and sg_layout to have the same rank",
            _ if ll.is_some() != ld.is_some() => "lane_layout and lane_data must be used together",
            _ if differ(ld, ll) => "expected lane_data and lane_layout to have the same rank",
            _ if or.is_some() && sl.is_none() && ll.is_none() => "expected sg_layout/lane_layout being used with order",
            _ if differ(or, sl) => "expected order and sg_layout to have the same rank",
            _ if differ(or, ll) => "expected order and lane_layout to have the same rank",
            _ => return Ok(()),
        };
        Err(why.into())
    }

    fn rank(&self) -> usize {
        [&self.sg_layout, &self.inst_data, &self.lane_layout].into_iter().find_map(|x| x.as_ref().map(Vec::len)).unwrap_or(0)
    }

    fn distributes(&self, shape: &[i64]) -> bool {
        let get = |x: &Option<Vec<i64>>| x.clone().unwrap_or_default();
        let mut cur = shape.to_vec();
        if self.sg_layout.is_some() {
            let Some(next) = Self::distributed(&cur, &get(&self.sg_layout), &get(&self.sg_data)) else { return false };
            cur = next;
            if self.inst_data.is_none() && self.lane_layout.is_none() {
                return true;
            }
        }
        if let Some(inst) = &self.inst_data {
            if inst.len() != cur.len() || cur.iter().zip(inst).any(|(d, i)| *i == 0 || d % i != 0) {
                return false;
            }
            cur.clone_from(inst);
            if self.lane_layout.is_none() {
                return true;
            }
        }
        Self::distributed(&cur, &get(&self.lane_layout), &get(&self.lane_data)).is_some()
    }

    fn distributed(shape: &[i64], layout: &[i64], sub: &[i64]) -> Option<Vec<i64>> {
        if sub.is_empty() || layout.len() < shape.len() || sub.len() < shape.len() {
            return None;
        }
        shape
            .iter()
            .zip(layout.iter().zip(sub))
            .map(|(&dim, (&l, &s))| match l.checked_mul(s).filter(|u| *u != 0) {
                Some(unit) if dim % unit == 0 => Some(dim / l).filter(|d| d % s == 0),
                _ => (dim == s).then_some(dim),
            })
            .collect()
    }
}

fn params(body: &str) -> Vec<(&str, &str)> {
    let inner = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or("");
    inner.split(',').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect()
}

pub(crate) struct XeGpu;

impl XeGpu {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn tensor_desc(opt: &MlirOpt, body: &str) -> Result<(), String> {
        let mut p = Parser::new(body, opt);
        let mut shape = Vec::new();
        let r: crate::R<(Type<'_>, Vec<Attribute<'_>>)> = (|| {
            p.expect("<")?;
            loop {
                p.ws();
                match p.rest().as_bytes().first() {
                    Some(b'?') => {
                        p.skip(1);
                        shape.push(-1);
                    }
                    Some(c) if c.is_ascii_digit() => shape.push(p.number()?),
                    _ => break,
                }
                p.ws();
                if !p.rest().starts_with('x') {
                    return p.err("expected 'x' in dimension list");
                }
                p.skip(1);
            }
            let elem = p.ty()?;
            let mut attrs = Vec::new();
            while p.eat(",") {
                attrs.push(p.attr()?);
            }
            p.expect(">")?;
            Ok((elem, attrs))
        })();
        let (elem, attrs) = r.map_err(|e| e.placed(body).to_string())?;
        if shape.is_empty() {
            return Err("expected non-zero rank tensor".into());
        }
        let mut layout = None;
        for a in &attrs {
            let Attribute::Extended { ext, .. } = a else { return Err(alloc::format!("unexpected attribute `{a}`")) };
            let body = ext.body.as_deref().unwrap_or("");
            match ext.name.strip_prefix("xegpu.").and_then(|m| AttrKind::try_from(m).ok()) {
                Some(AttrKind::Layout) => {
                    let l = Layout::read(opt, body)?;
                    l.verify()?;
                    layout = Some(l);
                }
                Some(AttrKind::BlockTdesc) => {
                    if shape.len() > 1 && params(body).iter().any(|(k, v)| *k == "memory_space" && *v == "slm") {
                        return Err("SLM is only supported for 1D block tensor".into());
                    }
                }
                None => {}
            }
        }
        if !matches!(elem, Type::Integer { .. } | Type::Float(_)) {
            return Err(alloc::format!("unsupported element type {elem}: expected integer or float"));
        }
        if let Some(l) = layout {
            if shape.len() != l.rank() {
                return Err("expected layout rank to match tensor rank".into());
            }
            if shape.iter().all(|d| *d > 0) && !l.distributes(&shape) {
                return Err(alloc::format!("cannot distribute {shape:?} using the layout"));
            }
        }
        Ok(())
    }
}

impl XeGpu {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// The case of a `#xegpu.cache_hint<..>` property (`None`: unset)
    pub(super) fn hint(op: &Operation<'_>, name: &str) -> Option<String> {
        let text = crate::op::prop(op, name)?.to_string();
        Some(text.rsplit_once('<').and_then(|(_, r)| r.split_once('>')).map_or(text.clone(), |(c, _)| c.trim().into()))
    }

    /// The rank of a `!xegpu.tensor_desc<AxBxT, ..>`
    pub(super) fn tdesc_rank(t: &Type<'_>) -> Option<usize> {
        let crate::Extended { name, body: Some(body), .. } = t.extended()? else { return None };
        (name == "xegpu.tensor_desc").then_some(())?;
        let shape = body.trim().strip_prefix('<')?.split([',', '>']).next()?;
        Some(shape.split('x').count() - 1)
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn ints(op: &Operation<'_>, name: &str) -> Option<Vec<i64>> {
        match crate::op::prop(op, name)? {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| v.trim().parse().ok()).collect(),
            _ => None,
        }
    }

    pub(super) fn dims(t: &Type<'_>) -> Option<Vec<i64>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => s.shape.as_ref()?.iter().map(|d| match d {
                crate::Dim::Static(k) | crate::Dim::Scalable(k) => Some(*k),
                crate::Dim::Dynamic => None,
            }).collect(),
            _ => None,
        }
    }

    /// `verifyDpasDimensions`
    pub(super) fn dpas(a: &[i64], b: &[i64], r: &[i64]) -> Result<(), String> {
        let (ar, br, rr) = (a.len(), b.len(), r.len());
        if ar == 1 && br == 1 && rr == 1 {
            return Ok(());
        }
        if ar < 2 {
            return Err("A operand must be at least a 2D vector.".into());
        }
        if br < 2 {
            return Err("B operand must be at least a 2D vector.".into());
        }
        if rr < 2 {
            return Err("Result must be at least a 2D vector.".into());
        }
        if br == ar + 1 {
            return Ok(());
        }
        if ar != br || ar != rr {
            return Err("Rank mismatch among A, B, and result.".into());
        }
        let n = ar - 2;
        for i in 0..n {
            if a[i] != r[i] {
                return Err(alloc::format!("Batch dimension mismatch at dim {i}: A has {} but result has {}.", a[i], r[i]));
            }
            if a[i] != b[i] {
                return Err(alloc::format!("Batch dimension mismatch at dim {i}: A has {} but B has {}.", a[i], b[i]));
            }
        }
        if b[n] != a[n + 1] {
            return Err(alloc::format!("K-dimension mismatch: A has K={} but B has K={}.", a[n + 1], b[n]));
        }
        if a[n] != r[n] {
            return Err(alloc::format!("M-dimension mismatch: A has M={} but result has M={}.", a[n], r[n]));
        }
        if b[n + 1] != r[n + 1] {
            return Err(alloc::format!("N-dimension mismatch: B has N={} but result has N={}.", b[n + 1], r[n + 1]));
        }
        Ok(())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `StoreNdOp::verify`: the value's shape against the tensor descriptor's
    pub(super) fn store_nd(op: &Operation<'_>) -> Result<(), String> {
        let (Some(val), Some(desc)) = (op.ty.inputs.first(), op.ty.inputs.get(1)) else { return Ok(()) };
        let Some(v) = Self::dims(val) else { return Ok(()) };
        let text = desc.to_string();
        let Some(body) = text.trim().strip_prefix("!xegpu.tensor_desc<").and_then(|b| b.strip_suffix('>')) else { return Ok(()) };
        let first = body.split(',').next().unwrap_or("");
        let Some(t) = first.rsplit_once('x').map(|(d, _)| d).map(|d| d.split('x').map(|x| x.trim().parse::<i64>().ok()).collect::<Option<Vec<i64>>>()) else { return Ok(()) };
        let Some(t) = t else { return Ok(()) };
        let shape = |d: &[i64]| alloc::format!("[{}]", d.iter().map(|x| alloc::format!("{x}")).collect::<Vec<_>>().join(", "));
        let (te, ve): (i64, i64) = (t.iter().product(), v.iter().product());
        if v.len() == 1 && ve < te {
            if body.contains("layout") {
                return Err("TensorDesc doesn't need LayoutAttr for SIMT code".into());
            }
            if te % ve != 0 {
                return Err(alloc::format!("Value shape {} is not a valid distribution for tensor descriptor '{text}'", shape(&v)));
            }
            return Ok(());
        }
        if t != v && !body.contains("array_length") {
            return Err(alloc::format!("Value shape {} is not consistent with tensor descriptor '{text}'", shape(&v)));
        }
        Ok(())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn op_why(op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len();
        let name = op.name.strip_prefix("xegpu.").unwrap_or("");
        // the cache hints: of reads, or of writes
        let allowed: Option<&[&str]> = match name {
            "prefetch_nd" | "load_nd" | "prefetch" | "load" => Some(&["cached", "uncached", "streaming", "read_invalidate"]),
            "store_nd" | "store" => Some(&["cached", "uncached", "write_back", "write_through"]),
            _ => None,
        };
        if let Some(allowed) = allowed {
            for (k, h) in ["l1_hint", "l2_hint", "l3_hint"].iter().enumerate() {
                if let Some(c) = Self::hint(op, h)
                    && !allowed.contains(&&*c)
                {
                    let a = crate::op::prop(op, h).map(|a| a.to_string()).unwrap_or_default();
                    return Err(alloc::format!("invalid l{}_hint: {a}", k + 1));
                }
            }
        }
        match name {
            "prefetch_nd" | "load_nd" | "store_nd" if typed => {
                let desc = if name == "store_nd" { op.ty.inputs.get(1) } else { op.ty.inputs.first() };
                if let (Some(rank), Some(offs)) = (desc.and_then(Self::tdesc_rank), Self::ints(op, "const_offsets"))
                    && offs.len() != rank
                {
                    return Err("Mismatched ranks between offsets and tensor descriptor".into());
                }
                if name == "store_nd" {
                    Self::store_nd(op)?;
                }
            }
            "prefetch" if typed => {
                let int = matches!(op.ty.inputs.first(), Some(Type::Integer { .. }));
                let align = crate::op::prop(op, "offset_align_byte").is_some();
                if int && !align {
                    return Err("offset_align_byte is required with integer source.".into());
                }
                if align && !int {
                    return Err("offset_align_byte only allowed with integer source.".into());
                }
            }
            "create_nd_tdesc" if typed => {
                let empty = |n: &str| Self::ints(op, n).is_none_or(|v| v.is_empty());
                if matches!(op.ty.inputs.first(), Some(Type::Integer { .. })) && (empty("const_shape") || empty("const_strides")) {
                    return Err("expecting strides and shape to be present for integer source.".into());
                }
            }
            "dpas" | "dpas_mx" if typed => {
                if let (Some(a), Some(b), Some(r)) = (op.ty.inputs.first().and_then(Self::dims), op.ty.inputs.get(1).and_then(Self::dims), op.ty.results.first().and_then(Self::dims)) {
                    Self::dpas(&a, &b, &r)?;
                }
            }
            "load" | "store" if typed && op.ty.results.len() == op.results.len() => {
                let (value, offsets, mask) = if name == "load" { (op.ty.results.first(), op.ty.inputs.get(1), op.ty.inputs.get(2)) } else { (op.ty.inputs.first(), op.ty.inputs.get(2), op.ty.inputs.get(3)) };
                let int = |n: &str| match crate::op::prop(op, n) {
                    Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                    _ => None,
                };
                if let Some(size) = int("contiguity") {
                    let Some(inner) = offsets.and_then(Self::dims).and_then(|d| d.last().copied()) else {
                        return Err("contiguity requires vector offsets (one per lane).".into());
                    };
                    if size < 2 {
                        return Err(alloc::format!("contiguity = {size} (must be >= 2)"));
                    }
                    if inner % size != 0 {
                        return Err(alloc::format!("contiguity = {size} (must divide the innermost offsets dim {inner})"));
                    }
                }
                let chunk = int("chunk_size").unwrap_or(1);
                let (Some(v), Some(m)) = (value.and_then(Self::dims), mask) else { return Ok(()) };
                let vsize: i64 = v.iter().product();
                let mvec = Self::dims(m);
                let ovec = offsets.and_then(Self::dims);
                if mvec.is_none() && ovec.is_none() {
                    if vsize != chunk {
                        return Err(alloc::format!("value elements must match chunk size {chunk}"));
                    }
                    return Ok(());
                }
                let Some(ms) = mvec else { return Err("Expecting a vector type mask.".into()) };
                let msize: i64 = ms.iter().product();
                if chunk > 1 {
                    if v.len() == 1 && vsize != chunk {
                        return Err(alloc::format!("value elements must match chunk size {chunk}"));
                    }
                } else if vsize != msize {
                    return Err("Mask should match value except the chunk size dim.".into());
                }
                if msize == 1 {
                    return Ok(());
                }
                let mut want = v.clone();
                if chunk > 1 {
                    want.pop();
                }
                if want != ms {
                    return Err("Mask should match value except the chunk size dim.".into());
                }
            }
            "load_matrix" | "store_matrix" if typed => {
                // `AllElementTypesMatch` of a `!xegpu.mem_desc<..xT>` and a vector or scalar
                let (desc, data, names) = if name == "load_matrix" { (op.ty.inputs.first(), op.ty.results.first(), "{mem_desc, res}") } else { (op.ty.inputs.get(1), op.ty.inputs.first(), "{mem_desc, data}") };
                let elem = desc.and_then(|t| {
                    let text = t.to_string();
                    let body = text.trim().strip_prefix("!xegpu.mem_desc<")?.strip_suffix('>')?;
                    let first = body.split(',').next()?;
                    Some(String::from(first.rsplit('x').next()?.trim()))
                });
                if let (Some(e), Some(d)) = (elem, data)
                    && e != d.element_type().to_string()
                {
                    return Err(alloc::format!("failed to verify that all of {names} have same element type"));
                }
            }
            "truncf" if typed => {
                if let (Some(a), Some(b)) = (op.ty.inputs.first().and_then(Type::bit_width), op.ty.results.first().and_then(Type::bit_width))
                    && a <= b
                {
                    return Err("input type must be wider than result type.".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for XeGpu {
    fn op(&self, _v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::op_why(op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }

    #[inline]
    fn namespace(&self) -> &str {
        "xegpu"
    }
}

#[cfg(any())] // phase 4 2c: gated
impl crate::VerifyDialect for super::XegpuDialect<'_> {
    fn verify_type<'a, O: crate::Registry<'a>>(v: &crate::VerifyCx<'_, 'a, O>, t: &Type<'_>) -> Result<(), Invalid> {
        match t {
            Type::Extended(e) if e.mnemonic() == "tensor_desc" => XeGpu::tensor_desc(v.opt(), e.body.as_deref().unwrap_or("")).map_err(|why| Invalid::DialectType { ty: t.to_string(), why }),
            _ => Ok(()),
        }
    }

    fn verify_attr<'a, O: crate::Registry<'a>>(v: &crate::VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        let body = ext.body.as_deref().unwrap_or("");
        let r = match AttrKind::try_from(ext.mnemonic()) {
            Ok(AttrKind::Layout) => Layout::read(v.opt(), body).and_then(|l| l.verify()),
            _ => Ok(()),
        };
        r.map_err(|why| Invalid::DialectAttr { attr: a.to_string(), why })
    }
}
