//! `LowerQuantOps`：`quant.qcast` / `quant.dcast` 展开成 arith 运算（MLIR 的 `--lower-quant-ops`，`LowerQuantOps.cpp`）。
//!
//! 量化值先用 `quant.scast` 取出存储整数。每层量化（`!quant.uniform<i8:f32, s:z>`）在标量或张量上直接算（张量的 scale /
//! zero point 用 `tensor.splat` 铺开；无秩张量先用 `shape` 方言摊平成一维、算完再 `tensor.reshape` 回去）；每通道量化与
//! sub-channel 量化把 scale / zero point 做成常量张量，用 `linalg.generic` 按通道（或块）取（无秩张量按通道轴摊平成三维）。
//! 量化：`x / s (+ z)` 转整数，存储类型带范围时再夹到范围内；反量化：`(q (- z)) * s`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, Extended, FloatKind, IntoStatic, OpId, ShapedKind, Signedness, Str, Ty, Type, ValueId};
use mlirformat::dialects::{arith, linalg, quant, shape, tensor};
use mlirformat::{At, Exec, SsaCfg};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 展开 `quant.qcast` / `quant.dcast`
pub struct LowerQuantOps {
    behaviors: Behaviors,
}

impl Default for LowerQuantOps {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl LowerQuantOps {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LowerQuantOps {
    fn name(&self) -> &str {
        "lower-quant-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<quant::QuantizeCastOp>() || ssa.op(o).is::<quant::DequantizeCastOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            let quantize = rw.ssa().op(o).is::<quant::QuantizeCastOp>();
            if !(Lower { rw: &mut rw, at: At::Before(o), quantize }).op(o) {
                return Err(PassError::new(self.name(), "量化类型不认识（只支持 !quant.uniform）").at(o));
            }
        }
        Ok(())
    }
}

/// 量化参数的排布
enum Params {
    /// 每层：一对 scale / zero point
    Layer(String, i64),
    /// 每通道：通道轴，各通道的 scale / zero point
    Axis(usize, Vec<(String, i64)>),
    /// sub-channel：各维的块大小（维, 块大小），scale / zero point 张量的形状与元素
    Sub(Vec<(usize, i64)>, Vec<i64>, Vec<(String, i64)>),
}

/// `!quant.uniform<..>`（上游 `UniformQuantizedType` 一族）
struct Quantized {
    signed: bool,
    width: u32,
    /// 存储类型显式写了范围时的 (min, max)
    bounds: Option<(i64, i64)>,
    expressed: Type<'static>,
    params: Params,
}

impl Quantized {
    fn from_type(t: &Type<'_>) -> Option<Self> {
        let e = t.extended()?;
        if &*e.name != "quant.uniform" {
            return None;
        }
        let inner = e.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')?.trim();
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
            let blocks = blocks.split(',').map(|b| b.split_once(':').and_then(|(d, s)| Some((d.trim().parse().ok()?, s.trim().parse().ok()?)))).collect::<Option<Vec<_>>>()?;
            let mut shape = Vec::new();
            let mut leaves = Vec::new();
            nested(params, 0, &mut shape, &mut leaves)?;
            (ex, Params::Sub(blocks, shape, leaves.into_iter().map(param).collect::<Option<_>>()?))
        } else if let Some(list) = params.strip_prefix('{') {
            let (ex, axis) = rest.rsplit_once(':')?;
            let ps = list.strip_suffix('}')?.split(',').map(param).collect::<Option<Vec<_>>>()?;
            (ex, Params::Axis(axis.trim().parse().ok()?, ps))
        } else {
            let (s, z) = param(params)?;
            (rest, Params::Layer(s, z))
        };
        let expressed = match expressed.trim() {
            "f16" => Type::Float(FloatKind::F16),
            "bf16" => Type::Float(FloatKind::BF16),
            "f32" => Type::Float(FloatKind::F32),
            "f64" => Type::Float(FloatKind::F64),
            _ => return None,
        };
        Some(Self { signed, width, bounds, expressed, params })
    }

    /// 存储类型（无符号的也是无符号性不定的整数）
    fn storage(&self) -> Type<'static> {
        Type::Integer { signedness: Signedness::Signless, width: self.width }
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

/// 按最外层第一个 `,` 分成两段
fn split_top(s: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '<' | '{' | '(' | '[' => depth += 1,
            '>' | '}' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => return Some((&s[..i], &s[i + 1..])),
            _ => {}
        }
    }
    None
}

fn tensor_of(shape: Vec<Dim>, elem: Type<'static>) -> Type<'static> {
    Type::Shaped(Box::new(mlircontext::Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: Box::new(elem), extras: Vec::new() }))
}

fn statics(dims: &[i64]) -> Vec<Dim> {
    dims.iter().map(|&d| Dim::Static(d)).collect()
}

/// 元素换成 `elem`（标量就是 `elem`）
fn with_elem(t: &Type<'_>, elem: &Type<'static>) -> Type<'static> {
    match t.shaped() {
        Some(s) => Type::Shaped(Box::new(mlircontext::Shaped { kind: s.kind, shape: s.shape.clone(), elem: Box::new(elem.clone()), extras: Vec::new() })),
        None => elem.clone(),
    }
}

/// `[..]` 按 `shape` 嵌套；元素全相同时写成 splat（`<v>`，同 MLIR 打印）
fn dense_body(shape: &[i64], leaves: &[String]) -> String {
    if let Some(first) = leaves.first()
        && leaves.iter().all(|l| l == first)
    {
        return format!("<{first}>");
    }
    fn go(shape: &[i64], leaves: &[String], at: &mut usize) -> String {
        let Some((&n, rest)) = shape.split_first() else {
            *at += 1;
            return leaves[*at - 1].clone();
        };
        let items: Vec<String> = (0..n).map(|_| go(rest, leaves, at)).collect();
        format!("[{}]", items.join(", "))
    }
    let mut at = 0;
    format!("<{}>", go(shape, leaves, &mut at))
}

/// 在 `at` 处建 op 的小工具
struct Lower<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: At,
    quantize: bool,
}

impl<'a> Lower<'_, '_, 'a> {
    fn val<T: mlircontext::Op<'a>>(&mut self, t: &T) -> ValueId {
        let o = self.rw.create_at(t, self.at);
        self.rw.ssa().op(o).result(0)
    }

    fn ty(&self, v: ValueId) -> Type<'static> {
        self.rw.ssa().value(v).ty().clone().into_static()
    }

    fn constant(&mut self, value: Attribute<'static>, ty: Type<'static>) -> ValueId {
        self.val(&arith::Constant { value, result: ty, ..Default::default() })
    }

    fn index(&mut self, k: i64) -> ValueId {
        self.constant(Attribute::of_int(i128::from(k), Type::Index), Type::Index)
    }

    /// 上游 `tensor::getMixedSizes` 里的动态维（`tensor.dim`）
    fn dynamic_sizes(&mut self, v: ValueId) -> Vec<ValueId> {
        let shape = self.ty(v).shaped().and_then(|s| s.shape.clone()).unwrap_or_default();
        let mut out = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            if matches!(d, Dim::Dynamic) {
                let c = self.index(i as i64);
                out.push(self.val(&tensor::DimOp { source: v, index: c, result: Type::Index, ..Default::default() }));
            }
        }
        out
    }

    /// 上游 `getScalarOrTensorConstant`：`reference` 是张量时把标量 `s` 铺成同形状
    fn splat(&mut self, s: ValueId, reference: &Type<'static>, sizes: &[ValueId]) -> ValueId {
        if reference.shaped().is_none() {
            return s;
        }
        let t = with_elem(reference, &self.ty(s));
        self.val(&tensor::SplatOp { input: s, dynamic_sizes: sizes.to_vec(), aggregate: t, ..Default::default() })
    }

    fn int_to_float(&mut self, v: ValueId, to: Type<'static>, signed: bool) -> ValueId {
        if signed { self.val(&arith::SIToFP { input: v, out: to, ..Default::default() }) } else { self.val(&arith::UIToFP { input: v, out: to, ..Default::default() }) }
    }

    fn is_zero(&self, v: ValueId) -> bool {
        self.rw.ssa().value(v).defining::<arith::Constant>().is_some_and(|c| (matches!(&c.value, Attribute::Int { .. }) && c.value.as_i64() == Some(0)))
    }

    /// 上游 `quantizeValue` / `dequantizeValue`
    fn convert(&mut self, q: &Quantized, input: ValueId, sizes: &[ValueId], scale: ValueId, zero: ValueId) -> ValueId {
        let in_ty = self.ty(input);
        let scale = self.splat(scale, &in_ty, sizes);
        let scale_ty = self.ty(scale);
        if self.quantize {
            let scaled = self.val(&arith::DivF { lhs: input, rhs: scale, result: in_ty.clone(), ..Default::default() });
            let mut stored = scaled;
            if !self.is_zero(zero) {
                let z = self.splat(zero, &in_ty, sizes);
                let z = self.int_to_float(z, scale_ty.clone(), q.signed);
                stored = self.val(&arith::AddF { lhs: scaled, rhs: z, result: in_ty.clone(), ..Default::default() });
            }
            let st = with_elem(&in_ty, &q.storage());
            let int = if q.signed { self.val(&arith::FPToSI { input: stored, out: st.clone(), ..Default::default() }) } else { self.val(&arith::FPToUI { input: stored, out: st.clone(), ..Default::default() }) };
            let Some((lo, hi)) = q.bounds else { return int };
            let lo = self.constant(Attribute::of_int(i128::from(lo), q.storage()), q.storage());
            let hi = self.constant(Attribute::of_int(i128::from(hi), q.storage()), q.storage());
            let lo = self.splat(lo, &st, sizes);
            let hi = self.splat(hi, &st, sizes);
            return if q.signed {
                let m = self.val(&arith::MaxSI { lhs: int, rhs: lo, result: st.clone(), ..Default::default() });
                self.val(&arith::MinSI { lhs: m, rhs: hi, result: st, ..Default::default() })
            } else {
                let m = self.val(&arith::MaxUI { lhs: int, rhs: lo, result: st.clone(), ..Default::default() });
                self.val(&arith::MinUI { lhs: m, rhs: hi, result: st, ..Default::default() })
            };
        }
        let mut r = self.int_to_float(input, scale_ty.clone(), q.signed);
        if !self.is_zero(zero) {
            let z = self.splat(zero, &in_ty, sizes);
            let z = self.int_to_float(z, scale_ty.clone(), q.signed);
            r = self.val(&arith::SubF { lhs: r, rhs: z, result: scale_ty.clone(), ..Default::default() });
        }
        self.val(&arith::MulF { lhs: r, rhs: scale, result: scale_ty, ..Default::default() })
    }

    /// 无秩张量摊平：`axis` 为 `Some((轴, 长))` 时摊成 `?x长x?`，否则摊成一维；返回摊平后的值与原形状
    fn flatten(&mut self, input: ValueId, axis: Option<(usize, i64)>) -> (ValueId, ValueId) {
        let extent = tensor_of(vec![Dim::Dynamic], Type::Index);
        let elem = self.ty(input).shaped().map(|s| s.elem.as_ref().clone().into_static()).unwrap_or(Type::NoneType);
        let extent = self.rw.ssa().interners().legacy_ty(&extent);
        let shape = self.val(&shape::ShapeOfOp { arg: input, result: extent, ..Default::default() });
        let (sizes, flat) = match axis {
            None => {
                let n = self.val(&shape::NumElementsOp { shape, result: Ty::INDEX, ..Default::default() });
                (vec![n], vec![Dim::Dynamic])
            }
            Some((axis, len)) => {
                let a = self.index(axis as i64);
                let a1 = self.index(axis as i64 + 1);
                let l = self.rw.create_at(&shape::SplitAtOp { operand: shape, index: a, head: extent, tail: extent, ..Default::default() }, self.at);
                let left = self.rw.ssa().op(l).result(0);
                let nl = self.val(&shape::NumElementsOp { shape: left, result: Ty::INDEX, ..Default::default() });
                let r = self.rw.create_at(&shape::SplitAtOp { operand: shape, index: a1, head: extent, tail: extent, ..Default::default() }, self.at);
                let right = self.rw.ssa().op(r).result(1);
                let nr = self.val(&shape::NumElementsOp { shape: right, result: Ty::INDEX, ..Default::default() });
                let n = self.index(len);
                (vec![nl, n, nr], vec![Dim::Dynamic, Dim::Static(len), Dim::Dynamic])
            }
        };
        let st = tensor_of(vec![Dim::Static(sizes.len() as i64)], Type::Index);
        let s = self.val(&tensor::FromElementsOp { elements: sizes, result: st, ..Default::default() });
        let v = self.val(&tensor::ReshapeOp { source: input, shape: s, result: tensor_of(flat, elem), ..Default::default() });
        (v, shape)
    }

    fn unflatten(&mut self, v: ValueId, shape: ValueId) -> ValueId {
        let elem = self.ty(v).shaped().map(|s| s.elem.as_ref().clone().into_static()).unwrap_or(Type::NoneType);
        let t = Type::Shaped(Box::new(mlircontext::Shaped { kind: ShapedKind::Tensor, shape: None, elem: Box::new(elem), extras: Vec::new() }));
        self.val(&tensor::ReshapeOp { source: v, shape, result: t, ..Default::default() })
    }

    /// 常量张量（`leaves` 是元素的文字）
    fn dense(&mut self, shape: &[i64], leaves: &[String], elem: Type<'static>) -> ValueId {
        let t = tensor_of(statics(shape), elem);
        let a = Attribute::Builtin { name: Str::from("dense"), body: Str::from(dense_body(shape, leaves)), ty: Some(t.clone()) };
        self.constant(a, t)
    }

    /// 按通道 / 块取 scale 与 zero point 的 `linalg.generic`（`map` 是 scale / zero point 的索引映射）
    fn generic(&mut self, q: &Quantized, input: ValueId, scales: ValueId, zeros: ValueId, map: AffineMap) -> ValueId {
        let in_ty = self.ty(input);
        let rank = in_ty.shaped().and_then(|s| s.shape.as_ref()).map_or(0, Vec::len) as u32;
        let elem = if self.quantize { q.storage() } else { q.expressed.clone() };
        let sizes = self.dynamic_sizes(input);
        let out_ty = with_elem(&in_ty, &elem);
        let init = self.val(&tensor::EmptyOp { dynamic_sizes: sizes, result: out_ty.clone(), ..Default::default() });
        let id = AffineMap { dims: rank, syms: 0, results: (0..rank).map(AffineExpr::Dim).collect() };
        let par = Attribute::Extended { ext: Box::new(Extended { name: Str::from("linalg.iterator_type"), body: Some(Str::from("<parallel>")), params: Vec::new() }), ty: None };
        let g = self.rw.create_at(
            &linalg::Generic {
                inputs: vec![input, scales, zeros],
                outputs: vec![init],
                indexing_maps: Attribute::Array(vec![Attribute::from(&id), Attribute::from(&map), Attribute::from(&map), Attribute::from(&id)]),
                iterator_types: Attribute::Array(vec![par; rank as usize]),
                result_tensors: vec![out_ty],
                ..Default::default()
            },
            self.at,
        );
        let r = self.rw.ssa().op(g).regions()[0];
        let b = self.rw.add_block(r);
        let in_elem = in_ty.shaped().map(|s| s.elem.as_ref().clone().into_static()).unwrap_or(Type::NoneType);
        let a_in = self.rw.add_arg(b, in_elem);
        let a_s = self.rw.add_arg(b, q.expressed.clone());
        let a_z = self.rw.add_arg(b, q.storage());
        self.rw.add_arg(b, elem);
        let saved = self.at;
        self.at = At::End(b);
        let res = self.convert(q, a_in, &[], a_s, a_z);
        self.rw.create_at(&linalg::Yield { values: vec![res], ..Default::default() }, At::End(b));
        self.at = saved;
        self.rw.ssa().op(g).result(0)
    }

    /// 上游 `convertQuantized`
    fn quantized(&mut self, q: &Quantized, input: ValueId) -> Option<ValueId> {
        let unranked = self.ty(input).shaped().is_some_and(|s| s.shape.is_none());
        match &q.params {
            Params::Layer(s, z) => {
                let (input, shape) = if unranked { let (v, s) = self.flatten(input, None); (v, Some(s)) } else { (input, None) };
                let scale = self.constant(Attribute::Float { lit: Str::from(s.clone()), ty: Some(q.expressed.clone()) }, q.expressed.clone());
                let zero = self.constant(Attribute::of_int(i128::from(*z), q.storage()), q.storage());
                let sizes = self.dynamic_sizes(input);
                let r = self.convert(q, input, &sizes, scale, zero);
                Some(match shape {
                    Some(s) => self.unflatten(r, s),
                    None => r,
                })
            }
            Params::Axis(axis, ps) => {
                let (input, shape, axis) = if unranked {
                    let (v, s) = self.flatten(input, Some((*axis, ps.len() as i64)));
                    (v, Some(s), 1)
                } else {
                    (input, None, *axis)
                };
                let n = [ps.len() as i64];
                let scales: Vec<String> = ps.iter().map(|p| p.0.clone()).collect();
                let zeros: Vec<String> = ps.iter().map(|p| format!("{}", p.1)).collect();
                let sv = self.dense(&n, &scales, q.expressed.clone());
                let zv = self.dense(&n, &zeros, q.storage());
                let rank = self.ty(input).shaped().and_then(|s| s.shape.as_ref()).map_or(0, Vec::len) as u32;
                let map = AffineMap { dims: rank, syms: 0, results: vec![AffineExpr::Dim(axis as u32)] };
                let r = self.generic(q, input, sv, zv, map);
                Some(match shape {
                    Some(s) => self.unflatten(r, s),
                    None => r,
                })
            }
            Params::Sub(blocks, shape, ps) => {
                if unranked {
                    return None;
                }
                let scales: Vec<String> = ps.iter().map(|p| p.0.clone()).collect();
                let zeros: Vec<String> = ps.iter().map(|p| format!("{}", p.1)).collect();
                let sv = self.dense(shape, &scales, q.expressed.clone());
                let zv = self.dense(shape, &zeros, q.storage());
                let rank = self.ty(input).shaped().and_then(|s| s.shape.as_ref()).map_or(0, Vec::len);
                let mut results = vec![AffineExpr::Const(0); rank];
                for &(d, size) in blocks {
                    *results.get_mut(d)? = AffineExpr::Dim(d as u32).floor_div(AffineExpr::Const(size));
                }
                let map = AffineMap { dims: rank as u32, syms: 0, results };
                Some(self.generic(q, input, sv, zv, map))
            }
        }
    }

    /// 换掉一个 `quant.qcast` / `quant.dcast`；量化类型不认识时为假
    fn op(mut self, o: OpId) -> bool {
        let input = self.rw.ssa().op(o).operands()[0];
        let result = self.rw.ssa().op(o).result(0);
        let qty = if self.quantize { self.ty(result) } else { self.ty(input) };
        let scalar = qty.shaped().map_or(qty.clone(), |s| s.elem.as_ref().clone().into_static());
        let Some(q) = Quantized::from_type(&scalar) else { return false };
        let res_ty = self.ty(result);
        if self.quantize {
            let Some(r) = self.quantized(&q, input) else { return false };
            let result = self.rw.ssa().interners().legacy_ty(&res_ty);
            let s = self.val(&quant::StorageCastOp { input: r, result, ..Default::default() });
            self.rw.replace(o, &[s]);
        } else {
            let st = with_elem(&qty, &q.storage());
            let result = self.rw.ssa().interners().legacy_ty(&st);
            let stored = self.val(&quant::StorageCastOp { input, result, ..Default::default() });
            let Some(r) = self.quantized(&q, stored) else { return false };
            self.rw.replace(o, &[r]);
        }
        true
    }
}
