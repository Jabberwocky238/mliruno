//! `ArmSmeOuterProductFusion`：把串在累加器上的 2 / 4 个加宽的 `arm.sme.outerproduct` 合成一条 2 路 / 4 路加宽外积
//! （MLIR 的 `-arm-sme-outer-product-fusion`，`OuterProductFusion.cpp`），在贪心驱动里跑（同 `applyPatternsGreedily`）。
//!
//! - 2 路：`op2(acc = op1)`，两条的操作数都由同一种扩展（`extf` / `extsi` / `extui`）从 `vector<[4]xf16|bf16|i16>` 来，
//!   结果 `vector<[4]x[4]xf32|i32>`；操作数（掩码也是）两两 `vector.interleave` 后换成 `fmopa_2way` / `smopa_2way` / …
//!   （`kind<sub>` 换 `*mops_2way`）；
//! - 4 路：4 条串成链，`vector<[4]xi8>` → `vector<[4]x[4]xi32>` 或 `vector<[2]xi16>` → `vector<[2]x[2]xi64>`，左右可以
//!   是不同的整数扩展（`sumopa_4way` / `usmopa_4way`）；按 (1,3)、(2,4) 两两交错后再交错；
//! - 前面的外积必须只有这一个使用者（否则合了也删不掉），合并的几条 kind 相同、要么都带掩码要么都不带；
//! - 先把"从扩展结果里取一段"换成"取一段再扩展"（`vector.extract` 取出一维可伸缩向量、`vector.scalable.extract`），
//!   好让外积的操作数直接是扩展（优先级 1024，同 MLIR）。

use alloc::boxed::Box;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, FloatKind, OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, arm, vector};
use StaticSingleAssignment;

use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arm-sme-outer-product-fusion
pub struct ArmSmeOuterProductFusion {
    driver: Canonicalize,
}

impl Default for ArmSmeOuterProductFusion {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(SwapExtract).add(SwapScalableExtract).add(Fuse2Way).add(Fuse4Way);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl ArmSmeOuterProductFusion {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for ArmSmeOuterProductFusion {
    fn name(&self) -> &str {
        "arm-sme-outer-product-fusion"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 扩展的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ext {
    F,
    SI,
    UI,
}

impl Ext {
    /// `v` 由扩展定义时给出（种类, 扩展前的值）
    fn of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(Self, ValueId)> {
        let val = ssa.value(v);
        if let Some(e) = val.defining::<arith::ExtF>() {
            return Some((Self::F, e.input));
        }
        if let Some(e) = val.defining::<arith::ExtSI>() {
            return Some((Self::SI, e.input));
        }
        val.defining::<arith::ExtUI>().map(|e| (Self::UI, e.input))
    }

    /// 在 `before` 前建一个这种扩展：`input` → `out`
    fn create(self, rw: &mut Rewriter<'_, '_>, input: ValueId, out: Ty, before: OpId) -> ValueId {
        let o = match self {
            Self::F => rw.create(&arith::ExtF { input, out: rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, before),
            Self::SI => rw.create(&arith::ExtSI { input, out: rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, before),
            Self::UI => rw.create(&arith::ExtUI { input, out: rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, before),
        };
        rw.ssa().op(o).result(0)
    }
}

/// `t`（向量）换成元素类型 `elem`
fn with_elem(t: Ty, elem: Ty) -> Ty {
    let mut t = t.clone().into_static();
    if let TypeData::Shaped(s) = &mut t {
        s.elem = Box::new(elem.clone().into_static());
    }
    t
}

/// `vector.interleave` 的结果类型：最后一维翻倍
fn interleaved(t: Ty) -> Ty {
    let mut t = t.clone().into_static();
    if let TypeData::Shaped(s) = &mut t
        && let Some(d) = s.shape.as_mut().and_then(|v| v.last_mut())
    {
        *d = match *d {
            Dim::Static(n) => Dim::Static(2 * n),
            Dim::Scalable(n) => Dim::Scalable(2 * n),
            Dim::Dynamic => Dim::Dynamic,
        };
    }
    t
}

/// 在 `before` 前交错 `a`、`b`
fn interleave(rw: &mut Rewriter<'_, '_>, a: ValueId, b: ValueId, before: OpId) -> ValueId {
    let result = interleaved(rw.ssa().value(a).ty());
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&result);
    let o = rw.create(&vector::InterleaveOp { lhs: a, rhs: b, result: result_ty, ..Default::default() }, before);
    rw.ssa().op(o).result(0)
}

/// 外积是不是减（`kind<sub>`；缺省是加）
fn is_sub(kind: &Option<Attr>) -> bool {
    kind.as_ref().is_some_and(|k| k.enum_word() == Some("sub"))
}

/// 一条外积里合并要用的东西
struct Part {
    lhs: (Ext, ValueId),
    rhs: (Ext, ValueId),
    masks: Option<(ValueId, ValueId)>,
    acc: Option<ValueId>,
    sub: bool,
    result: Ty,
}

impl Part {
    /// 操作数都是扩展来的外积（不是返回 `None`）
    fn of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Self> {
        let o = ssa.op(op).get::<arm::SmeOuterProductOp>()?;
        Some(Self {
            lhs: Ext::of(ssa, o.lhs)?,
            rhs: Ext::of(ssa, o.rhs)?,
            masks: o.lhs_mask.zip(o.rhs_mask),
            acc: o.acc,
            sub: is_sub(&o.kind),
            result: ssa.cfg().interners().legacy_type(o.result).clone(),
        })
    }

    /// 结果是 `result`、两边扩展前都是 `input`，扩展是 (`l`, `r`)
    fn fits(&self, ssa: &StaticSingleAssignment<'_>, result: Ty, input: Ty, l: Ext, r: Ext) -> bool {
        self.result == *result && self.lhs.0 == l && self.rhs.0 == r && ssa.value(self.lhs.1).ty() == input && ssa.value(self.rhs.1).ty() == input
    }

    /// 累加器由另一条只有这一个使用者、kind 与掩码情形相同的外积定义时给出它
    fn previous(&self, ssa: &StaticSingleAssignment<'_>) -> Option<Self> {
        let acc = self.acc?;
        let prev = ssa.value(acc).defining_op()?;
        ssa.op(prev).get::<arm::SmeOuterProductOp>()?;
        if ssa.value(acc).uses().len() != 1 {
            return None;
        }
        let p = Self::of(ssa, prev)?;
        (p.sub == self.sub && p.masks.is_some() == self.masks.is_some()).then_some(p)
    }
}

/// 各维都可伸缩的向量类型（`vector<[4]x[4]xf32>` 一类）
fn scalable(dims: &[i64], elem: Ty) -> Ty {
    Type::vector(dims, &[true, true][..dims.len()], elem)
}

/// 两条加宽外积合成 2 路加宽外积（MLIR `OuterProductFusion2Way`）
struct Fuse2Way;

impl<'a> Rule<'a> for Fuse2Way {
    type Root = arm::SmeOuterProductOp;

    fn rewrite(&self, _r: &arm::SmeOuterProductOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(op2) = Part::of(ssa, op) else { return false };
        let Some(op1) = op2.previous(ssa) else { return false };
        let both = |res: Ty, input: Ty, e: Ext| op1.fits(ssa, res, input, e, e) && op2.fits(ssa, res, input, e, e);
        let (f32_tile, i32_tile) = (scalable(&[4, 4], Ty::F32), scalable(&[4, 4], Ty::I32));
        let i16_vec = scalable(&[4], Ty::I16);
        let ok = both(&f32_tile, &scalable(&[4], Ty::F16), Ext::F)
            || both(&f32_tile, &scalable(&[4], Ty::BF16), Ext::F)
            || both(&i32_tile, &i16_vec, Ext::SI)
            || both(&i32_tile, &i16_vec, Ext::UI);
        if !ok {
            return false;
        }
        let lhs = interleave(rw, op1.lhs.1, op2.lhs.1, op);
        let rhs = interleave(rw, op1.rhs.1, op2.rhs.1, op);
        let (lhs_mask, rhs_mask) = match op1.masks.zip(op2.masks) {
            Some(((l1, r1), (l2, r2))) => (Some(interleave(rw, l1, l2, op)), Some(interleave(rw, r1, r2, op))),
            None => (None, None),
        };
        let (acc, result) = (op1.acc, op2.result.clone());
        let n = match (op2.lhs.0, op2.sub) {
            (Ext::F, false) => rw.create(&arm::SmeFmopa2wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            (Ext::SI, false) => rw.create(&arm::SmeSmopa2wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            (Ext::UI, false) => rw.create(&arm::SmeUmopa2wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            (Ext::F, true) => rw.create(&arm::SmeFmops2wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            (Ext::SI, true) => rw.create(&arm::SmeSmops2wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            (Ext::UI, true) => rw.create(&arm::SmeUmops2wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
        };
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// 四条加宽外积合成 4 路加宽外积（MLIR `OuterProductFusion4Way`）
struct Fuse4Way;

impl<'a> Rule<'a> for Fuse4Way {
    type Root = arm::SmeOuterProductOp;

    fn rewrite(&self, _r: &arm::SmeOuterProductOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(op4) = Part::of(ssa, op) else { return false };
        let Some(op3) = op4.previous(ssa) else { return false };
        let Some(op2) = op3.previous(ssa) else { return false };
        let Some(op1) = op2.previous(ssa) else { return false };
        let chain = [&op1, &op2, &op3, &op4];
        let all = |res: Ty, input: Ty, l: Ext, r: Ext| chain.iter().all(|p| p.fits(ssa, res, input, l, r));
        let ints = [(Ext::SI, Ext::SI), (Ext::UI, Ext::UI), (Ext::SI, Ext::UI), (Ext::UI, Ext::SI)];
        let (i32_tile, i8_vec) = (scalable(&[4, 4], Ty::I32), scalable(&[4], Ty::I8));
        let (i64_tile, i16_vec) = (scalable(&[2, 2], Ty::I64), scalable(&[2], Ty::I16));
        let ok = ints.iter().any(|&(l, r)| all(&i32_tile, &i8_vec, l, r) || all(&i64_tile, &i16_vec, l, r));
        if !ok {
            return false;
        }
        let ext = (op4.lhs.0, op4.rhs.0);
        let pack4 = |rw: &mut Rewriter<'_, '_>, v: [ValueId; 4]| {
            let a = interleave(rw, v[0], v[2], op);
            let b = interleave(rw, v[1], v[3], op);
            interleave(rw, a, b, op)
        };
        let lhs = pack4(rw, chain.map(|p| p.lhs.1));
        let rhs = pack4(rw, chain.map(|p| p.rhs.1));
        let masks: Option<Vec<(ValueId, ValueId)>> = chain.iter().map(|p| p.masks).collect();
        let (lhs_mask, rhs_mask) = match masks {
            Some(m) => (Some(pack4(rw, [m[0].0, m[1].0, m[2].0, m[3].0])), Some(pack4(rw, [m[0].1, m[1].1, m[2].1, m[3].1]))),
            None => (None, None),
        };
        let (acc, result) = (op1.acc, op4.result.clone());
        let n = match (ext, op4.sub) {
            ((Ext::SI, Ext::SI), false) => rw.create(&arm::SmeSmopa4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::UI, Ext::UI), false) => rw.create(&arm::SmeUmopa4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::SI, Ext::UI), false) => rw.create(&arm::SmeSumopa4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::UI, Ext::SI), false) => rw.create(&arm::SmeUsmopa4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::SI, Ext::SI), true) => rw.create(&arm::SmeSmops4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::UI, Ext::UI), true) => rw.create(&arm::SmeUmops4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::SI, Ext::UI), true) => rw.create(&arm::SmeSumops4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            ((Ext::UI, Ext::SI), true) => rw.create(&arm::SmeUsmops4wayOp { lhs, rhs, lhs_mask, rhs_mask, acc, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op),
            _ => return false,
        };
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `vector.extract`（结果是一维可伸缩向量）取自扩展：先取再扩展（MLIR `SwapVectorExtractOfArithExtend`）
struct SwapExtract;

impl<'a> Rule<'a> for SwapExtract {
    type Root = vector::ExtractOp;
    const BENEFIT: u16 = 1024;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Ok(v) = Shaped::vector(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if v.scalable_dims().iter().filter(|&&s| s).count() != 1 {
            return false;
        }
        let Some((ext, src)) = Ext::of(rw.ssa(), r.source) else { return false };
        let elem = rw.ssa().value(src).ty().element_type().clone().into_static();
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&with_elem(rw.ssa().cfg().interners().legacy_type(r.result), &elem));
        let n = rw.create(&vector::ExtractOp { source: src, result: result_ty, ..r.clone() }, op);
        let x = rw.ssa().op(n).result(0);
        let e = ext.create(rw, x, rw.ssa().cfg().interners().legacy_type(r.result).clone(), op);
        rw.replace(op, &[e]);
        true
    }
}

/// `vector.scalable.extract` 取自扩展：先取再扩展（MLIR `SwapVectorScalableExtractOfArithExtend`）
struct SwapScalableExtract;

impl<'a> Rule<'a> for SwapScalableExtract {
    type Root = vector::ScalableExtractOp;
    const BENEFIT: u16 = 1024;

    fn rewrite(&self, r: &vector::ScalableExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((ext, src)) = Ext::of(rw.ssa(), r.source) else { return false };
        let elem = rw.ssa().value(src).ty().element_type().clone().into_static();
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&with_elem(rw.ssa().cfg().interners().legacy_type(r.result), &elem));
        let n = rw.create(&vector::ScalableExtractOp { source: src, result: result_ty, ..r.clone() }, op);
        let x = rw.ssa().op(n).result(0);
        let e = ext.create(rw, x, rw.ssa().cfg().interners().legacy_type(r.result).clone(), op);
        rw.replace(op, &[e]);
        true
    }
}
