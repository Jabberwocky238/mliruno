//! xegpu 方言自己的结构约束（`XeGPUOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。
//! 报错文字同上游（不带 op 名，由宏加）。layout 的"能否分发"（`DistributeLayoutAttr::isDistributable`）照上游三段
//! （子组、指令数据、通道）算；layout 缺字段、或是 `#xegpu.slice` 时按可分发处理（宁可漏报，不误报）。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, OpId, ShapedKind, Type, ValueId};

use crate::{Constraint, SsaCfg, VerifyMsg};

/// 类型正文按顶层逗号切开（去掉外层 `<..>`）
fn parts(body: &str) -> Vec<&str> {
    let body = body.trim();
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    for (i, c) in body.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(body[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(body[start..].trim());
    out
}

/// `key = [1, 2]` / `key = 3` 形式的值（在属性 / 类型正文文字里找）
fn field<'t>(text: &'t str, key: &str) -> Option<&'t str> {
    let mut at = 0;
    while let Some(i) = text[at..].find(key) {
        let i = at + i;
        let before_ok = i == 0 || !text.as_bytes()[i - 1].is_ascii_alphanumeric() && text.as_bytes()[i - 1] != b'_';
        let rest = text[i + key.len()..].trim_start();
        if before_ok && let Some(v) = rest.strip_prefix('=') {
            let v = v.trim_start();
            let end = if v.starts_with('[') { v.find(']').map_or(v.len(), |e| e + 1) } else { v.find(|c: char| c == ',' || c == '>').unwrap_or(v.len()) };
            let v = v[..end].trim();
            // 整数可带类型后缀（`2 : i64`）
            return Some(if v.starts_with('[') { v } else { v.split(':').next().unwrap_or(v).trim() });
        }
        at = i + key.len();
    }
    None
}

fn ints(v: &str) -> Vec<i64> {
    v.trim_matches(|c| c == '[' || c == ']').split(',').filter_map(|x| x.trim().parse().ok()).collect()
}

/// `!xegpu.tensor_desc<形状x元素, 属性..>` 的信息
struct TDesc {
    shape: Vec<i64>,
    elem: Type<'static>,
    array_length: i64,
    memory_space: i64,
    has_layout: bool,
}

fn tdesc(ty: &Type<'_>) -> Option<TDesc> {
    let Type::Extended(e) = ty else { return None };
    if &*e.name != "xegpu.tensor_desc" {
        return None;
    }
    let body = e.body.as_deref()?;
    let ps = parts(body);
    let vec = crate::text::parse_type(&format!("vector<{}>", ps.first()?)).ok()?;
    let array_length = field(body, "array_length").and_then(|v| v.parse().ok()).unwrap_or(1);
    let memory_space = match field(body, "memory_space") {
        Some("slm") | Some("3") => 3,
        _ => 0,
    };
    let has_layout = ps.iter().any(|p| p.starts_with("#xegpu.layout"));
    Some(TDesc { shape: vec.dims().unwrap_or_default(), elem: vec.element_type().clone().into(), array_length, memory_space, has_layout })
}

/// 上游 `getShapeOf`：shaped 取形状，标量为 `[1]`
fn shape_of(ty: &Type<'_>) -> Vec<i64> {
    match ty.dims() {
        Some(d) if ty.shaped().is_some() => d,
        _ => alloc::vec![1],
    }
}

fn is_vector(ty: &Type<'_>) -> bool {
    ty.shaped().is_some_and(|s| s.kind == ShapedKind::Vector)
}

/// 上游 `makeString`
fn make_string(v: &[i64]) -> String {
    format!("[{}]", v.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "))
}

/// `#xegpu.layout<..>` 的一个整数数组字段
fn layout_ints(text: &str, key: &str) -> Option<Vec<i64>> {
    field(text, key).map(ints)
}

/// 上游 `computeDistributedShape`：`layout` 与 `sub`（sg_data / lane_data）
fn distribute(shape: &[i64], layout: &[i64], sub: &[i64]) -> Option<Vec<i64>> {
    if sub.is_empty() || layout.len() != shape.len() || sub.len() != shape.len() {
        return None;
    }
    let mut out = Vec::with_capacity(shape.len());
    for (i, &dim) in shape.iter().enumerate() {
        let unit = layout[i] * sub[i];
        if unit != 0 && dim % unit == 0 {
            let d = dim / layout[i];
            if d % sub[i] != 0 {
                return None;
            }
            out.push(d);
        } else {
            if dim != sub[i] {
                return None;
            }
            out.push(dim);
        }
    }
    Some(out)
}

/// 上游 `DistributeLayoutAttr::isDistributable`；拿不准时为真
fn distributable(layout: &Attribute<'_>, shape: &[i64]) -> bool {
    distributable_text(&layout.to_string(), shape)
}

fn distributable_text(text: &str, shape: &[i64]) -> bool {
    let text = String::from(text);
    if !text.starts_with("#xegpu.layout") {
        return true;
    }
    let mut cur = shape.to_vec();
    let (sg_layout, sg_data) = (layout_ints(&text, "sg_layout"), layout_ints(&text, "sg_data"));
    let inst = layout_ints(&text, "inst_data");
    let (lane_layout, lane_data) = (layout_ints(&text, "lane_layout"), layout_ints(&text, "lane_data"));
    if let Some(sl) = &sg_layout {
        let Some(sd) = &sg_data else { return true };
        let Some(next) = distribute(&cur, sl, sd) else { return false };
        cur = next;
        if inst.is_none() && lane_layout.is_none() {
            return true;
        }
    }
    if let Some(id) = &inst {
        if id.len() != cur.len() {
            return true;
        }
        if cur.iter().zip(id).any(|(&d, &k)| k == 0 || d % k != 0) {
            return false;
        }
        cur = id.clone();
        if lane_layout.is_none() {
            return true;
        }
    }
    match (&lane_layout, &lane_data) {
        (Some(ll), Some(ld)) => distribute(&cur, ll, ld).is_some(),
        _ => true,
    }
}

/// 缓存提示：读的（`isReadHintOrNone`）/ 写的（`isWriteHintOrNone`）
fn hint_ok(a: &Option<Attribute<'_>>, read: bool) -> bool {
    let Some(a) = a else { return true };
    let t = a.to_string();
    let kind = t.split('<').nth(1).map_or("", |s| s.trim_end_matches('>').trim());
    if read { matches!(kind, "cached" | "uncached" | "streaming" | "read_invalidate") } else { matches!(kind, "cached" | "uncached" | "write_back" | "write_through") }
}

fn hints(l1: &Option<Attribute<'_>>, l2: &Option<Attribute<'_>>, l3: &Option<Attribute<'_>>, read: bool) -> Result<(), crate::VerifyMsg> {
    for (n, h) in [("l1_hint", l1), ("l2_hint", l2), ("l3_hint", l3)] {
        if !hint_ok(h, read) {
            return Err(format!("invalid {n}: {}", h.as_ref().map(ToString::to_string).unwrap_or_default()).into());
        }
    }
    Ok(())
}

/// 偏移个数（动态值 + 静态数组）
fn offsets_len(offsets: &[ValueId], consts: &Attribute<'_>) -> usize {
    let s = consts.dense_values().unwrap_or_default();
    if s.is_empty() { offsets.len() } else { s.len() }
}

/// `xegpu.create_nd_tdesc`：`CreateNdDescOp::verify`
pub struct CreateNdDesc;

impl Constraint<(&ValueId, &Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for CreateNdDesc {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, shape, strides, cshape, cstrides, td): (&ValueId, &Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Some(t) = tdesc(td) else { return Ok(()) };
        let src = ssa.value(*source).ty();
        let memref = src.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef);
        let n = |vs: &Vec<ValueId>, c: &Option<Attribute<'static>>| c.as_ref().and_then(Attribute::dense_values).map_or(vs.len(), |v| v.len().max(vs.len()));
        // 没给大小 / 步长时取 memref 的
        let (sizes, strs) = if memref && n(shape, cshape) == 0 {
            let r = src.dims().unwrap_or_default().len();
            (r, r)
        } else {
            (n(shape, cshape), n(strides, cstrides))
        };
        let src_space = match src.shaped() {
            Some(s) if s.kind == ShapedKind::MemRef => mlircontext::MemRefType::try_from(src).ok().and_then(|m| m.memory_space().and_then(|a| a.int_value())).map_or(0, |v| v as i64),
            _ => 0,
        };
        if src_space != t.memory_space {
            return Err(format!("Memory space mismatch. Source: {src_space}, TensorDesc: {}", t.memory_space).into());
        }
        if src.int_width().is_some() && (sizes == 0 || strs == 0) {
            return Err(String::from("expecting strides and shape to be present for integer source.").into());
        }
        if sizes != strs {
            return Err(String::from("Expecting the rank of shape, strides, and source (if source is a memref) should match with each other.").into());
        }
        if t.shape.len() > sizes {
            return Err(String::from("Expecting the TensorDesc rank is not greater than the ranks of shape, strides or the memref source.").into());
        }
        if memref && *src.element_type() != t.elem {
            return Err(String::from("TensorDesc should have the same element type with the source if it is a memref.\n").into());
        }
        Ok(())
    }
}

/// `xegpu.prefetch_nd`：`PrefetchNdOp::verify`
pub struct PrefetchNd;

impl Constraint<(&ValueId, &Vec<ValueId>, &Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for PrefetchNd {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (td, offsets, consts, l1, l2, l3, layout): (&ValueId, &Vec<ValueId>, &Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let Some(t) = tdesc(ssa.value(*td).ty()) else { return Ok(()) };
        hints(l1, l2, l3, true)?;
        if offsets_len(offsets, consts) != t.shape.len() {
            return Err(String::from("Mismatched ranks between offsets and tensor descriptor").into());
        }
        if let Some(l) = layout
            && !distributable(l, &t.shape)
        {
            return Err(String::from("TensorDesc shape is not distributable with the layout").into());
        }
        Ok(())
    }
}

/// `xegpu.load_nd`：`LoadNdOp::verify`
pub struct LoadNd;

impl Constraint<(&ValueId, &Vec<ValueId>, &Attribute<'static>, &bool, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for LoadNd {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (td, offsets, consts, packed, transpose, l1, l2, l3, layout, value): (&ValueId, &Vec<ValueId>, &Attribute<'static>, &bool, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>),
    ) -> Result<(), crate::VerifyMsg> {
        let ty = ssa.value(*td).ty();
        let Some(t) = tdesc(ty) else { return Ok(()) };
        if !is_vector(value) {
            return Err(String::from("Invalid result, it should be a VectorType.\n").into());
        }
        hints(l1, l2, l3, true)?;
        let tdesc_elems = t.shape.iter().product::<i64>() * t.array_length;
        let value_shape = shape_of(value);
        let value_elems = value_shape.iter().product::<i64>();
        if value_elems < tdesc_elems && value_shape.len() == 1 {
            if t.has_layout {
                return Err(String::from("TensorDesc doesn't need LayoutAttr for SIMT code").into());
            }
            if value_elems == 0 || tdesc_elems % value_elems != 0 {
                return Err(format!("Result shape {} is not a valid distribution for tensor descriptor {ty}", make_string(&value_shape)).into());
            }
            return Ok(());
        }
        let mut ts = t.shape.clone();
        if let Some(tr) = transpose.as_ref().and_then(Attribute::dense_values)
            && tr.iter().all(|&s| (s as usize) < ts.len())
        {
            ts = tr.iter().map(|&s| t.shape[s as usize]).collect();
        }
        if *packed && t.shape.len() == 2 {
            let vnni = value_shape.last().copied().unwrap_or(1);
            if vnni != 0 {
                ts[0] /= vnni;
            }
            ts.push(vnni);
        }
        let mut stacked = ts.clone();
        let mut three = ts.clone();
        if t.array_length > 1 && !ts.is_empty() {
            stacked[0] *= t.array_length;
            three.insert(0, t.array_length);
        }
        if value_shape != stacked && value_shape != three {
            return Err(format!("Result shape {} is not consistent with tensor descriptor {ty}", make_string(&value_shape)).into());
        }
        if offsets_len(offsets, consts) != t.shape.len() {
            return Err(String::from("Mismatched ranks between offsets and tensor descriptor").into());
        }
        if let Some(l) = layout
            && !distributable(l, &t.shape)
        {
            return Err(String::from("TensorDesc shape is not distributable with the layout").into());
        }
        Ok(())
    }
}

/// `xegpu.store_nd`：`StoreNdOp::verify`
pub struct StoreNd;

impl Constraint<(&ValueId, &ValueId, &Vec<ValueId>, &Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for StoreNd {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (value, td, offsets, consts, l1, l2, l3, layout): (&ValueId, &ValueId, &Vec<ValueId>, &Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let ty = ssa.value(*td).ty();
        let Some(t) = tdesc(ty) else { return Ok(()) };
        let val = ssa.value(*value).ty();
        if !is_vector(val) {
            return Err(String::from("Expecting a VectorType result.\n").into());
        }
        hints(l1, l2, l3, false)?;
        if t.array_length > 1 {
            return Err(String::from("array length is not supported by store_nd.\n").into());
        }
        let tdesc_elems = t.shape.iter().product::<i64>();
        let vs = shape_of(val);
        let value_elems = vs.iter().product::<i64>();
        if vs.len() == 1 && value_elems < tdesc_elems {
            if t.has_layout {
                return Err(String::from("TensorDesc doesn't need LayoutAttr for SIMT code").into());
            }
            if value_elems == 0 || tdesc_elems % value_elems != 0 {
                return Err(format!("Value shape {} is not a valid distribution for tensor descriptor {ty}", make_string(&vs)).into());
            }
            return Ok(());
        }
        if t.shape != vs {
            return Err(format!("Value shape {} is not consistent with tensor descriptor {ty}", make_string(&vs)).into());
        }
        if offsets_len(offsets, consts) != t.shape.len() {
            return Err(String::from("Mismatched ranks between offsets and tensor descriptor").into());
        }
        if let Some(l) = layout
            && !distributable(l, &t.shape)
        {
            return Err(String::from("TensorDesc shape is not distributable with the layout").into());
        }
        Ok(())
    }
}

/// `xegpu.prefetch`：`PrefetchOp::verify`
pub struct Prefetch;

impl Constraint<(&ValueId, &ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for Prefetch {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, offsets, l1, l2, l3, align, layout): (&ValueId, &ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        hints(l1, l2, l3, true)?;
        let int = ssa.value(*source).ty().int_width().is_some();
        if int && align.is_none() {
            return Err(String::from("offset_align_byte is required with integer source.").into());
        }
        if align.is_some() && !int {
            return Err(String::from("offset_align_byte only allowed with integer source.").into());
        }
        let ot = ssa.value(*offsets).ty();
        if let Some(l) = layout
            && is_vector(ot)
            && !distributable(l, &shape_of(ot))
        {
            return Err(String::from("offset shape is not distributable with the layout").into());
        }
        Ok(())
    }
}

/// 上游 `isValidContiguity`
fn contiguity(c: &Option<Attribute<'_>>, offsets: &Type<'_>) -> Result<(), crate::VerifyMsg> {
    let Some(c) = c.as_ref().and_then(|a| a.int_value()) else { return Ok(()) };
    if !is_vector(offsets) {
        return Err(VerifyMsg::plain(String::from("contiguity requires vector offsets (one per lane).")));
    }
    let size = c as i64;
    let inner = shape_of(offsets).last().copied().unwrap_or(1);
    if size < 2 {
        return Err(VerifyMsg::plain(format!("contiguity = {size} (must be >= 2)")));
    }
    if inner % size != 0 {
        return Err(VerifyMsg::plain(format!("contiguity = {size} (must divide the innermost offsets dim {inner})")));
    }
    Ok(())
}

/// 上游 `isValidGatherScatterBufferParams`
fn gather_scatter(offsets: &Type<'_>, mask: &Type<'_>, value: &Type<'_>, chunk: i64) -> Result<(), crate::VerifyMsg> {
    let (mv, ov) = (is_vector(mask), is_vector(offsets));
    if !is_vector(value) {
        if chunk > 1 {
            return Err(VerifyMsg::plain(String::from("Expecting chunk size == 1 for scalar result")));
        }
        if mv || ov {
            return Err(VerifyMsg::plain(String::from("Expecting scalar mask and offsets.")));
        }
        return Ok(());
    }
    let value_shape = shape_of(value);
    let value_size = value_shape.iter().product::<i64>();
    if !mv && !ov {
        if value_size != chunk {
            return Err(VerifyMsg::plain(format!("value elements must match chunk size {chunk}")));
        }
        return Ok(());
    }
    if !mv {
        return Err(VerifyMsg::plain(String::from("Expecting a vector type mask.")));
    }
    let mask_shape = shape_of(mask);
    let mask_size = mask_shape.iter().product::<i64>();
    if chunk > 1 {
        if value_shape.len() == 1 && value_size != chunk {
            return Err(VerifyMsg::plain(format!("value elements must match chunk size {chunk}")));
        }
    } else if value_size != mask_size {
        return Err(VerifyMsg::plain(String::from("Mask should match value except the chunk size dim.")));
    }
    if mask_size == 1 {
        return Ok(());
    }
    let mut expect = value_shape;
    if chunk > 1 {
        expect.pop();
    }
    if expect != mask_shape {
        return Err(VerifyMsg::plain(String::from("Mask should match value except the chunk size dim.")));
    }
    Ok(())
}

/// `xegpu.load` / `xegpu.store`：`LoadGatherOp::verify` / `StoreScatterOp::verify` 共用
fn gather(ssa: &SsaCfg<'_>, mem: ValueId, offsets: ValueId, mask: ValueId, value: &Type<'_>, chunk: &Option<Attribute<'_>>, hs: (&Option<Attribute<'_>>, &Option<Attribute<'_>>, &Option<Attribute<'_>>), read: bool, layout: &Option<Attribute<'_>>, cont: &Option<Attribute<'_>>) -> Result<(), crate::VerifyMsg> {
    hints(hs.0, hs.1, hs.2, read)?;
    let chunk = chunk.as_ref().and_then(|a| a.int_value()).map_or(1, |v| v as i64);
    let m = ssa.value(mem).ty();
    if m.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef) && value.element_type() != m.element_type() {
        return Err(VerifyMsg::plain(String::from("Value should have the same element type as MemRef.")));
    }
    if let Some(l) = layout
        && !distributable(l, &shape_of(value))
    {
        return Err(String::from("Value shape is not distributable with the layout").into());
    }
    let ot = ssa.value(offsets).ty();
    contiguity(cont, ot)?;
    gather_scatter(ot, ssa.value(mask).ty(), value, chunk)
}

/// `xegpu.load`：`LoadGatherOp::verify`
pub struct LoadGather;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for LoadGather {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (source, offsets, mask, chunk, l1, l2, l3, layout, cont, value): (&ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>),
    ) -> Result<(), crate::VerifyMsg> {
        gather(ssa, *source, *offsets, *mask, value, chunk, (l1, l2, l3), true, layout, cont)
    }
}

/// `xegpu.store`：`StoreScatterOp::verify`
pub struct StoreScatter;

impl Constraint<(&ValueId, &ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for StoreScatter {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (value, dest, offsets, mask, chunk, l1, l2, l3, layout, cont): (&ValueId, &ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>),
    ) -> Result<(), crate::VerifyMsg> {
        let v = ssa.value(*value).ty().clone();
        gather(ssa, *dest, *offsets, *mask, &v, chunk, (l1, l2, l3), false, layout, cont)
    }
}

/// 上游 `verifyLayoutDistributable`
fn layout_dist(layout: &Option<Attribute<'_>>, shape: &[i64], name: &str) -> Result<(), crate::VerifyMsg> {
    match layout {
        Some(l) if !distributable(l, shape) => Err(format!("{name} shape is not distributable with the layout").into()),
        _ => Ok(()),
    }
}

/// 上游 `verifyDpasDimensions`
fn dpas_dims(a: &[i64], b: &[i64], r: &[i64]) -> Result<(), crate::VerifyMsg> {
    let (ar, br, rr) = (a.len(), b.len(), r.len());
    if ar == 1 && br == 1 && rr == 1 {
        return Ok(());
    }
    if ar < 2 {
        return Err(String::from("A operand must be at least a 2D vector.").into());
    }
    if br < 2 {
        return Err(String::from("B operand must be at least a 2D vector.").into());
    }
    if rr < 2 {
        return Err(String::from("Result must be at least a 2D vector.").into());
    }
    if br == ar + 1 {
        return Ok(());
    }
    if ar != br || ar != rr {
        return Err(String::from("Rank mismatch among A, B, and result.").into());
    }
    let batch = ar - 2;
    for i in 0..batch {
        if a[i] != r[i] {
            return Err(format!("Batch dimension mismatch at dim {i}: A has {} but result has {}.", a[i], r[i]).into());
        }
        if a[i] != b[i] {
            return Err(format!("Batch dimension mismatch at dim {i}: A has {} but B has {}.", a[i], b[i]).into());
        }
    }
    let (am, ak, bk, bn, rm, rn) = (a[batch], a[batch + 1], b[batch], b[batch + 1], r[batch], r[batch + 1]);
    if bk != ak {
        return Err(format!("K-dimension mismatch: A has K={ak} but B has K={bk}.").into());
    }
    if am != rm {
        return Err(format!("M-dimension mismatch: A has M={am} but result has M={rm}.").into());
    }
    if bn != rn {
        return Err(format!("N-dimension mismatch: B has N={bn} but result has N={rn}.").into());
    }
    Ok(())
}

/// `xegpu.dpas`：`DpasOp::verify`
pub struct Dpas;

impl Constraint<(&ValueId, &ValueId, &Option<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for Dpas {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, rhs, acc, la, lb, lcd, result): (&ValueId, &ValueId, &Option<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let (a, b, r) = (shape_of(ssa.value(*lhs).ty()), shape_of(ssa.value(*rhs).ty()), shape_of(result));
        layout_dist(lcd, &r, "Result")?;
        layout_dist(la, &a, "A")?;
        layout_dist(lb, &b, "B")?;
        if let Some(c) = acc
            && ssa.value(*c).ty() != result
        {
            return Err(String::from("Accumulator type must match result type.").into());
        }
        dpas_dims(&a, &b, &r)
    }
}

/// `xegpu.convert_layout`：`ConvertLayoutOp::verify`
pub struct ConvertLayout;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>)> for ConvertLayout {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, input, target): (&ValueId, &Attribute<'static>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        let (it, tt) = (input.to_string(), target.to_string());
        let wg = |t: &str| field(t, "sg_layout").is_some();
        let sg = |t: &str| !wg(t);
        if (!wg(&it) || !wg(&tt)) && (!sg(&it) || !sg(&tt)) {
            return Err(String::from("expected input layout and target layout be WgLayout or SgLayout at the same time.").into());
        }
        let ty = ssa.value(*source).ty();
        if is_vector(ty) {
            let s = shape_of(ty);
            if !distributable(input, &s) {
                return Err(String::from("invalid input layout, data cannot be evenly distributed.").into());
            }
            if !distributable(target, &s) {
                return Err(String::from("invalid target layout, data cannot be evenly distributed.").into());
            }
        }
        Ok(())
    }
}

/// `!xegpu.mem_desc<形状x元素, #xegpu.mem_layout<..>>` 的形状、块形状、步长
fn mem_desc(ty: &Type<'_>) -> Option<(Vec<i64>, Vec<i64>, Vec<i64>)> {
    let Type::Extended(e) = ty else { return None };
    let body = e.body.as_deref()?;
    let ps = parts(body);
    let vec = crate::text::parse_type(&format!("vector<{}>", ps.first()?)).ok()?;
    let block = field(body, "block").map(ints).unwrap_or_default();
    let stride = field(body, "stride").map(ints).unwrap_or_default();
    Some((vec.dims().unwrap_or_default(), block, stride))
}

/// 上游 `IsValidMatrixOpParams`（`load_matrix` / `store_matrix` 共用）
fn matrix(data: &Type<'_>, md: &Type<'_>, block_io: bool, layout: &Option<Attribute<'_>>) -> Result<(), crate::VerifyMsg> {
    if !is_vector(data) {
        if block_io {
            return Err(VerifyMsg::plain(String::from("subgroup_block_io are only allowed when result is a VectorType.")));
        }
        return Ok(());
    }
    let Some((mshape, block, strides)) = mem_desc(md) else { return Ok(()) };
    let ds = shape_of(data);
    if block_io && let Some(l) = layout {
        let t = l.to_string();
        if let (Some(ld), Some(ll)) = (layout_ints(&t, "lane_data"), layout_ints(&t, "lane_layout"))
            && !ld.is_empty()
        {
            if !ld[..ld.len() - 1].iter().all(|&x| x == 1) {
                return Err(VerifyMsg::plain(String::from("With subgroup_block_io, accessed data must be contiguous and coalesced.")));
            }
            for i in 0..ld.len() {
                if ll.get(i) != block.get(i) {
                    return Err(VerifyMsg::plain(String::from("With subgroup_block_io, the block shape must match the lane layout.")));
                }
                if ll.get(i).is_some_and(|&x| x != 1) && strides.get(i).is_some_and(|&s| s != 1) {
                    return Err(VerifyMsg::plain(String::from("With subgroup_block_io, the distributed dimensions must be contiguous.")));
                }
            }
        }
    }
    if let Some(l) = layout
        && !distributable(l, &ds)
    {
        return Err(VerifyMsg::plain("Value shape is not distributable with the layout"));
    }
    if ds.len() == mshape.len() && ds.iter().zip(&mshape).any(|(d, m)| d > m) {
        return Err(VerifyMsg::plain(String::from("data shape must not exceed mem_desc shape.")));
    }
    if block_io && block.is_empty() {
        return Err(VerifyMsg::plain(String::from("mem_desc must have block attribute when subgroup_block_io is set.")));
    }
    Ok(())
}

/// `xegpu.load_matrix`：`LoadMatrixOp::verify`
pub struct LoadMatrix;

impl Constraint<(&ValueId, &bool, &Option<Attribute<'static>>, &Type<'static>)> for LoadMatrix {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (md, block_io, layout, res): (&ValueId, &bool, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        matrix(res, ssa.value(*md).ty(), *block_io, layout)
    }
}

/// `xegpu.store_matrix`：`StoreMatrixOp::verify`
pub struct StoreMatrix;

impl Constraint<(&ValueId, &ValueId, &bool, &Option<Attribute<'static>>)> for StoreMatrix {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (data, md, block_io, layout): (&ValueId, &ValueId, &bool, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        matrix(ssa.value(*data).ty(), ssa.value(*md).ty(), *block_io, layout)
    }
}

/// `xegpu.truncf`：`TruncfOp::verify`
pub struct Truncf;

impl Constraint<(&ValueId, &Type<'static>)> for Truncf {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let w = |t: &Type<'_>| t.element_type().bit_width().unwrap_or(0);
        if w(ssa.value(*source).ty()) <= w(result) {
            return Err(String::from("input type must be wider than result type.").into());
        }
        Ok(())
    }
}

/// `xegpu.dpas_mx`：`DpasMxOp::verify`
pub struct DpasMx;

impl Constraint<(&ValueId, &ValueId, &Option<ValueId>, &Option<ValueId>, &Option<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for DpasMx {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (a, b, acc, sa, sb, la, lb, lcd, las, lbs, result): (&ValueId, &ValueId, &Option<ValueId>, &Option<ValueId>, &Option<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>),
    ) -> Result<(), crate::VerifyMsg> {
        let (ash, bsh, r) = (shape_of(ssa.value(*a).ty()), shape_of(ssa.value(*b).ty()), shape_of(result));
        layout_dist(lcd, &r, "Result")?;
        layout_dist(la, &ash, "A")?;
        layout_dist(lb, &bsh, "B")?;
        if let Some(c) = acc
            && ssa.value(*c).ty() != result
        {
            return Err(String::from("Accumulator type must match result type.").into());
        }
        dpas_dims(&ash, &bsh, &r)?;
        let batch = ash.len().saturating_sub(2);
        let vec2 = |v: &Option<ValueId>| v.map(|x| ssa.value(x).ty().clone()).filter(|t| is_vector(t) && shape_of(t).len() > 1).map(|t| shape_of(&t));
        let (sas, sbs) = (vec2(sa), vec2(sb));
        if let Some(s) = &sas {
            layout_dist(las, s, "ScaleA")?;
            if s[s.len() - 2] != ash[batch] {
                return Err(format!("Scale A M dimension [{}] must match A M dimension [{}].", s[s.len() - 2], ash[batch]).into());
            }
        }
        if let Some(s) = &sbs {
            layout_dist(lbs, s, "ScaleB")?;
            let bn = bsh.last().copied().unwrap_or(0);
            if s.last().copied().unwrap_or(0) != bn {
                return Err(format!("Scale B N dimension [{}] must match B N dimension [{bn}].", s.last().copied().unwrap_or(0)).into());
            }
        }
        if let (Some(x), Some(y)) = (&sas, &sbs)
            && x.last() != y.get(y.len() - 2)
        {
            return Err(format!("Scale K dimension mismatch: scale_a has K={} but scale_b has K={}.", x.last().copied().unwrap_or(0), y[y.len() - 2]).into());
        }
        Ok(())
    }
}

/// 元素类型与形状：tensor_desc 取其中的，其余取 shaped 的（上游 `getElementTypeOrSelf` / `getShape`）
fn elem_and_shape(ty: &Type<'_>) -> (Type<'static>, Vec<i64>) {
    match tdesc(ty) {
        Some(t) => (t.elem, t.shape),
        None => (mlircontext::IntoStatic::into_static(ty.element_type().clone()), shape_of(ty)),
    }
}

/// `xegpu.atomic_rmw`：`AllElementTypesMatch` / `AllShapesMatch<["tensorDesc", "value", "result"]>`
pub struct AtomicRmw;

impl Constraint<(&ValueId, &ValueId, &Type<'static>)> for AtomicRmw {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (td, value, result): (&ValueId, &ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let all = [elem_and_shape(ssa.value(*td).ty()), elem_and_shape(ssa.value(*value).ty()), elem_and_shape(result)];
        if all.iter().any(|(e, _)| *e != all[0].0) {
            return Err(String::from("failed to verify that all of {tensorDesc, value, result} have same element type").into());
        }
        if all.iter().any(|(_, s)| *s != all[0].1) {
            return Err(String::from("failed to verify that all of {tensorDesc, value, result} have same shape").into());
        }
        Ok(())
    }
}

/// `xegpu.create_mem_desc`：`AllMemSizesMatch<["source", "mem_desc"]>`（位数相同）
pub struct CreateMemDesc;

impl Constraint<(&ValueId, &Type<'static>)> for CreateMemDesc {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, md): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let src = ssa.value(*source).ty();
        let bits = |shape: &[i64], elem: &Type<'_>| shape.iter().product::<i64>() * i64::from(elem.bit_width().unwrap_or(0));
        let Some(s) = src.dims() else { return Ok(()) };
        let Type::Extended(e) = md else { return Ok(()) };
        let Some(body) = e.body.as_deref() else { return Ok(()) };
        let Some(v) = parts(body).first().and_then(|p| crate::text::parse_type(&format!("vector<{p}>")).ok()) else { return Ok(()) };
        if s.iter().any(|&d| d < 0) {
            return Ok(());
        }
        if bits(&s, src.element_type()) != bits(&v.dims().unwrap_or_default(), v.element_type()) {
            return Err(String::from("failed to verify that all of {source, mem_desc} have same size in bits").into());
        }
        Ok(())
    }
}

/// ODS `XeGPU_Nbarrier`
#[allow(non_camel_case_types)]
pub struct XeGPU_Nbarrier;

impl crate::TypeConstraint for XeGPU_Nbarrier {
    fn holds(ty: &Type<'_>) -> bool {
        matches!(ty, Type::Extended(e) if &*e.name == "xegpu.nbarrier")
    }
    fn summary() -> String {
        String::from("!xegpu.nbarrier a custom XeGPU type representing a barrier.")
    }
}

/// `xegpu.alloc_nbarrier`：`nbarrier_num` 是 `I64Attr`
pub struct AllocNbarrier;

impl Constraint<(&Attribute<'static>,)> for AllocNbarrier {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (n,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        match n {
            Attribute::Int { ty, .. } if ty.as_ref().is_none_or(|t| t.int_width() == Some((64, mlircontext::Signedness::Signless))) => Ok(()),
            _ => Err(String::from("attribute 'nbarrier_num' failed to satisfy constraint: 64-bit signless integer attribute").into()),
        }
    }
}

/// `xegpu.fence`：`memory_kind` 是 `XeGPU_MemorySpaceAttr`（global / slm），`fence_scope` 是 `XeGPU_FenceScopeAttr`（workgroup / gpu）
pub struct Fence;

impl Constraint<(&Attribute<'static>, &Attribute<'static>)> for Fence {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (kind, scope): (&Attribute<'static>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        // 枚举值是文字里最后一个词（`#xegpu.memory_space<global>`、`#xegpu<memory_space global>` 或裸的 `global`）
        let case = |a: &Attribute<'_>| a.to_string().rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_').find(|w| !w.is_empty()).unwrap_or("").to_ascii_lowercase();
        if !matches!(case(kind).as_str(), "global" | "slm") {
            return Err(String::from("attribute 'memory_kind' failed to satisfy constraint: Describe the location of data described by a `TensorDesc`:\n                 Global device memory (`Global`) or Shared local memory (`SLM`).").into());
        }
        if !matches!(case(scope).as_str(), "workgroup" | "gpu") {
            return Err(String::from("attribute 'fence_scope' failed to satisfy constraint: Describes the scope of fence.").into());
        }
        Ok(())
    }
}

/// 上游 `TensorDescType::verify`（类型自身的校验；读入类型时上游就查，这里在用到它的 op 上查）
fn tdesc_type(ty: &Type<'_>) -> Result<(), crate::VerifyMsg> {
    let Type::Extended(e) = ty else { return Ok(()) };
    if &*e.name != "xegpu.tensor_desc" {
        return Ok(());
    }
    let Some(body) = e.body.as_deref() else { return Ok(()) };
    let ps = parts(body);
    let Some(v) = ps.first().and_then(|p| crate::text::parse_type(&format!("vector<{p}>")).ok()) else { return Ok(()) };
    let shape = v.dims().unwrap_or_default();
    if shape.is_empty() {
        return Err(VerifyMsg::plain(String::from("expected non-zero rank tensor")));
    }
    if ps.iter().any(|p| p.starts_with("#xegpu.block_tdesc_attr")) && shape.len() > 1 && field(body, "memory_space") == Some("slm") {
        return Err(VerifyMsg::plain(String::from("SLM is only supported for 1D block tensor")));
    }
    let elem = v.element_type();
    if !matches!(elem, Type::Integer { .. } | Type::Float(_)) {
        return Err(VerifyMsg::plain(format!("unsupported element type '{elem}': expected integer or float")));
    }
    if let Some(l) = ps.iter().find(|p| p.starts_with("#xegpu.layout")) {
        let rank = ["sg_layout", "inst_data", "lane_layout", "sg_data", "lane_data"].iter().find_map(|k| layout_ints(l, k)).map(|v| v.len());
        if rank.is_some_and(|r| r != shape.len()) {
            return Err(VerifyMsg::plain(String::from("expected layout rank to match tensor rank")));
        }
        if !distributable_text(l, &shape) {
            return Err(VerifyMsg::plain(format!("cannot distribute [{}] using {l}", shape.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "))));
        }
    }
    Ok(())
}

/// `!xegpu.tensor_desc` 类型自身的校验（`TensorDescType::verify`），挂在产出 / 用到它的 op 上
pub struct TensorDescType;

impl Constraint<(&Type<'static>,)> for TensorDescType {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        tdesc_type(ty)
    }
}

/// ODS `XeGPU_ScalarType`：元素类型
fn scalar(t: &Type<'_>) -> bool {
    matches!(
        t.to_string().as_str(),
        "i1" | "i4" | "i8" | "i16" | "i32" | "i64" | "si1" | "si8" | "si16" | "si32" | "si64" | "ui1" | "ui8" | "ui16" | "ui32" | "ui64" | "f4E2M1FN" | "f8E4M3FN" | "f8E5M2" | "f8E8M0FNU" | "f16" | "f32" | "f64" | "bf16" | "tf32"
    )
}

const SCALARS: &str = "1-bit signless integer or 4-bit signless integer or 8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer or 1-bit signed integer or 8-bit signed integer or 16-bit signed integer or 32-bit signed integer or 64-bit signed integer or 1-bit unsigned integer or 8-bit unsigned integer or 16-bit unsigned integer or 32-bit unsigned integer or 64-bit unsigned integer or f4E2M1FN type or f8E4M3FN type or f8E5M2 type or f8E8M0FNU type or 16-bit float or 32-bit float or 64-bit float or bfloat16 type or tf32 type values";

fn memref_rank(t: &Type<'_>) -> Option<usize> {
    t.shaped().filter(|s| s.kind == ShapedKind::MemRef).map(|_| t.dims().unwrap_or_default().len())
}

/// ODS `XeGPU_GatherScatterBaseAddrType`：1D memref 或指针（`ui64` / `ui32` / `i64` / `i32`）
#[allow(non_camel_case_types)]
pub struct XeGPU_GatherScatterBaseAddrType;

impl crate::TypeConstraint for XeGPU_GatherScatterBaseAddrType {
    fn holds(ty: &Type<'_>) -> bool {
        (memref_rank(ty) == Some(1) && scalar(ty.element_type())) || matches!(ty.to_string().as_str(), "ui64" | "ui32" | "i64" | "i32")
    }

    fn summary() -> String {
        format!("1D memref of {SCALARS} or 64-bit unsigned integer or 32-bit unsigned integer or 64-bit signless integer or 32-bit signless integer")
    }
}

/// `create_mem_desc` 的源：SLM（地址空间 3）上静态 1D / 2D 的 memref
#[allow(non_camel_case_types)]
pub struct XeGPU_SlmMemRef;

impl crate::TypeConstraint for XeGPU_SlmMemRef {
    fn holds(ty: &Type<'_>) -> bool {
        let Some(r) = memref_rank(ty) else { return false };
        let space = mlircontext::MemRefType::try_from(ty).ok().and_then(|m| m.memory_space().and_then(|a| a.int_value()));
        (r == 1 || r == 2) && space == Some(3) && ty.dims().is_some_and(|d| d.iter().all(|&x| x >= 0)) && scalar(ty.element_type())
    }

    fn summary() -> String {
        format!("reside in share memory and statically 1d shaped memref of {SCALARS} or reside in share memory and statically 2d shaped memref of {SCALARS}")
    }
}

/// 数据与 `!xegpu.mem_desc` 的元素类型是否相同（ODS `AllElementTypesMatch`）
fn same_elem(data: &Type<'_>, md: &Type<'_>, what: &str) -> Result<(), crate::VerifyMsg> {
    let Type::Extended(e) = md else { return Ok(()) };
    let Some(v) = e.body.as_deref().and_then(|b| parts(b).first().and_then(|p| crate::text::parse_type(&format!("vector<{p}>")).ok())) else { return Ok(()) };
    if data.element_type() != v.element_type() {
        return Err(format!("failed to verify that all of {{mem_desc, {what}}} have same element type").into());
    }
    Ok(())
}

/// `load_matrix`：`AllElementTypesMatch<["mem_desc", "res"]>`
pub struct LoadMatrixElem;

impl Constraint<(&ValueId, &Type<'static>)> for LoadMatrixElem {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (md, res): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        same_elem(res, ssa.value(*md).ty(), "res")
    }
}

/// `store_matrix`：`AllElementTypesMatch<["mem_desc", "data"]>`
pub struct StoreMatrixElem;

impl Constraint<(&ValueId, &ValueId)> for StoreMatrixElem {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (data, md): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        same_elem(ssa.value(*data).ty(), ssa.value(*md).ty(), "data")
    }
}
