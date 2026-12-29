//! `ArmSmeVectorLegalization`：比一个 SME 瓦片大的可伸缩二维向量拆成多个瓦片（MLIR 的 `-arm-sme-vector-legalization`，
//! `VectorLegalization.cpp` 的 1:N 类型转换部分）。
//!
//! - 要拆的类型：二维、两维都可伸缩、元素是 SME 支持的整数 / 浮点，两维都是瓦片边长（128 / 元素位宽）的倍数；拆成
//!   行优先的若干 `vector<[m]x[m]xT>`。
//! - 改写（同上游各 pattern）：函数参数与返回值、`func.return`；`arith.constant` 的 splat 每个瓦片一份；
//!   `vector.outerproduct`（可在 `vector.mask` 里，掩码须是 `vector.create_mask`）按瓦片取左右的 `scalable.extract`；
//!   `vector.transfer_read` 按瓦片偏移下标（`vscale` 倍数）、各取对应的 `create_mask`；`vector.transfer_write` 写 memref
//!   且不转置、掩码各维不超过 16 时改成按行的存循环（`scf.for` 里逐行 `vector.extract` + 一维 `transfer_write`），否则
//!   按瓦片拆成多个写。
//! - 函数里有用到要拆类型、而这里不会改写的 op（如 `scf.for` 的迭代参数）时，整个函数不动。
//! - 预处理（贪心）：从 SME 式 `create_mask` 里取一片改成新的 `create_mask`；不合法的转置（源有在定长维左边的可伸缩维、
//!   结果合法）由（可扩展的）`transfer_read` 来时挪到内存：`memref.subview` + `memref.transpose` 后直接读合法形状。
//!   合法源的不合法转置直接写出时，逐片插进 SME 瓦片（`arm.sme.get_tile` + `vector.insert`）再按转置映射写（经 ZA）；
//!   列读（`vector<[n]x1xT>`）改成逐元素 `memref.load` 的循环，最后 `shape_cast`。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, FloatKind, TypeData, IdMap, OpId, Sym, Ty, ValueId};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{arith, arm, func, index, memref, scf, vector};
use mlircontext::{At, StaticSingleAssignment};

use crate::behaviors::{Behaviors, ViewTypes};
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arm-sme-vector-legalization
pub struct ArmSmeVectorLegalization {
    behaviors: Behaviors,
    /// 预处理（上游先跑一遍贪心）
    pre: Canonicalize,
}

impl Default for ArmSmeVectorLegalization {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(FoldExtractFromSmeMask).add(LiftIllegalTranspose).add(TransposeStoreViaZa).add(ColumnReadToLoop);
        let mut pre = Canonicalize::new();
        *pre.rules_mut() = rules;
        Self { behaviors: Behaviors::upstream(), pre }
    }
}

impl ArmSmeVectorLegalization {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for ArmSmeVectorLegalization {
    fn name(&self) -> &str {
        "arm-sme-vector-legalization"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.pre.run(cx, ssa, op, exec)?;
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            if convertible(ssa, f) {
                legalize(cx, &self.behaviors, ssa, f);
            }
        }
        Ok(())
    }
}

/// 要拆的类型：（瓦片类型, 瓦片边长（基数）, 行, 列（基数））
#[derive(Clone)]
struct Split {
    tile: Ty,
    m: i64,
    rows: i64,
    cols: i64,
}

impl Split {
    fn of(t: Ty) -> Option<Self> {
        let v = Shaped::vector(t).ok()?;
        let shape = v.shape()?;
        let [Dim::Scalable(r), Dim::Scalable(c)] = shape[..] else { return None };
        let elem = t.element_type();
        let bits: i64 = match elem {
            TypeData::Integer { width, .. } if matches!(width, 8 | 16 | 32 | 64 | 128) => i64::from(*width),
            TypeData::Float(FloatKind::F16 | FloatKind::BF16) => 16,
            Ty::F32 => 32,
            Ty::F64 => 64,
            _ => return None,
        };
        let m = 128 / bits;
        // 正好一个瓦片的已经合法（类型转换得到的就是它自己）
        if r % m != 0 || c % m != 0 || (r == m && c == m) {
            return None;
        }
        Some(Self { tile: Type::vector(&[m, m], &[true, true], elem.clone().into_static()), m, rows: r, cols: c })
    }

    fn count(&self) -> usize {
        ((self.rows / self.m) * (self.cols / self.m)) as usize
    }

    /// 各瓦片左上角（基数，乘 vscale 才是实际偏移），行优先；`transposed` 时交换行列
    fn tiles(&self, transposed: bool) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        let mut r = 0;
        while r < self.rows {
            let mut c = 0;
            while c < self.cols {
                out.push(if transposed { (c, r) } else { (r, c) });
                c += self.m;
            }
            r += self.m;
        }
        out
    }
}

/// 一维瓦片切片类型 `vector<[m]xT>`
fn slice_type(s: &Split) -> Ty {
    Type::vector(&[s.m], &[true], s.tile.element_type().clone())
}

/// 值 `v` 要拆
fn illegal(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    Split::of(ssa.value(v).ty()).is_some()
}

/// 掩码可用：没有，或由 `vector.create_mask` 来
fn mask_ok(ssa: &StaticSingleAssignment<'_>, mask: Option<ValueId>) -> bool {
    mask.is_none_or(|m| ssa.value(m).defining::<vector::CreateMaskOp>().is_some())
}

/// 置换映射（每个结果是一维、各不相同、个数等于维数）及它是否恒等
fn permutation(a: Attr) -> Option<bool> {
    let m = AffineMap::try_from(a).ok()?;
    if m.results.len() != m.dims as usize {
        return None;
    }
    let mut seen = vec![false; m.dims as usize];
    let mut identity = true;
    for (i, e) in m.results.iter().enumerate() {
        let AffineExpr::Dim(d) = e else { return None };
        let d = *d as usize;
        if seen[d] {
            return None;
        }
        seen[d] = true;
        identity &= d == i;
    }
    Some(identity)
}

/// 函数里用到要拆类型的 op 都会改写
fn convertible(ssa: &StaticSingleAssignment<'_>, f: OpId) -> bool {
    let ops: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
    let mut any = false;
    for o in ops {
        let op = ssa.op(o);
        let touches = op.operands().iter().chain(op.results()).any(|&v| illegal(ssa, v));
        if !touches {
            // 嵌套 region 的块参数（scf.for 迭代参数等）
            let blocks = op.regions().iter().flat_map(|&r| ssa.region(r).blocks().to_vec()).collect::<Vec<_>>();
            if blocks.iter().any(|&b| ssa.block(b).args().iter().any(|&a| illegal(ssa, a))) {
                return false;
            }
            continue;
        }
        any = true;
        let ok = if let Some(c) = op.get::<arith::Constant>() {
            matches!(&c.value, AttrData::Builtin { name, body, .. } if name == "dense" && !body.contains('['))
        } else if let Some(p) = op.get::<vector::OuterProductOp>() {
            let masked = op.parent_op().and_then(|m| ssa.op(m).get::<vector::MaskOp>());
            illegal(ssa, op.result(0)) && mask_ok(ssa, masked.map(|m| m.mask)) && p.acc.iter().all(|&a| illegal(ssa, a))
        } else if let Some(m) = op.get::<vector::MaskOp>() {
            // 包着外积的 `vector.mask`
            ssa.region(m.mask_region).blocks().first().and_then(|&b| ssa.block(b).first_op()).is_some_and(|i| ssa.op(i).is::<vector::OuterProductOp>()) && mask_ok(ssa, Some(m.mask))
        } else if op.is::<vector::YieldOp>() {
            op.parent_op().is_some_and(|p| ssa.op(p).is::<vector::MaskOp>())
        } else if let Some(r) = op.get::<vector::TransferReadOp>() {
            mask_ok(ssa, r.mask.first().copied()) && permutation(&r.permutation_map).is_some()
        } else if let Some(w) = op.get::<vector::TransferWriteOp>() {
            mask_ok(ssa, w.mask.first().copied()) && permutation(&w.permutation_map).is_some() && illegal(ssa, w.value_to_store) && !illegal(ssa, w.base)
        } else {
            op.is::<func::Return>()
        };
        if !ok {
            return false;
        }
    }
    let entry_args = ssa.op(f).get::<func::FuncOp>().and_then(|fo| ssa.region(fo.body).blocks().first().map(|&b| ssa.block(b).args().to_vec())).unwrap_or_default();
    any || entry_args.iter().any(|&a| illegal(ssa, a))
}

/// 改写一个函数
fn legalize(cx: PassCx<'_>, behaviors: &Behaviors, ssa: &mut StaticSingleAssignment<'_>, f: OpId) {
    let Some(fo) = ssa.op(f).get::<func::FuncOp>() else { return };
    let Some(&entry) = ssa.region(fo.body).blocks().first() else { return };
    let mut map: IdMap<ValueId, Vec<ValueId>> = IdMap::default();
    // 1. 入口块参数：要拆的后面插 N 个瓦片参数
    let args = ssa.block(entry).args().to_vec();
    let mut old_args = Vec::new();
    for (i, &a) in args.iter().enumerate().rev() {
        let Some(s) = Split::of(ssa.value(a).ty()) else { continue };
        let tiles: Vec<ValueId> = (0..s.count()).map(|k| { let h_ty = ssa.cfg().interners().legacy_ty(&s.tile); ssa.block_mut(entry).insert_arg(i + 1 + k, h_ty, None) }).collect();
        map.insert(a, tiles);
        old_args.push(i);
    }
    // 2. 逐个改写
    let ops: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
    let mut dead = Vec::new();
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
    for o in ops {
        if !rw.ssa().op(o).exists() {
            continue;
        }
        if rewrite(&mut rw, o, &mut map) {
            dead.push(o);
        }
    }
    drop(rw);
    // 3. 删掉被改写的 op（后的先删）、旧参数，更新函数类型
    for &o in dead.iter().rev() {
        if ssa.op(o).exists() {
            ssa.op_mut(o).erase();
        }
    }
    for i in old_args {
        ssa.block_mut(entry).erase_arg(i);
    }
    let inputs: Vec<Ty> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
    let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { return };
    let TypeData::Function(ft) = &fo.function_type else { return };
    let mut results = Vec::new();
    for r in &ft.results {
        match Split::of(r) {
            Some(s) => results.extend(vec![s.tile.clone(); s.count()]),
            None => results.push(r.clone().into_static()),
        }
    }
    fo.function_type = TypeData::Function(alloc::boxed::Box::new(FunctionType { inputs, results }));
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
    rw.update(f, &fo);
}

/// 在 `before` 前插 op 的小工具
struct At2<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
    vscale: Option<ValueId>,
}

impl At2<'_, '_, '_> {
    fn index(&mut self, k: i64) -> ValueId {
        let c = arith::Constant { value: Attribute::of_int(i128::from(k), Ty::INDEX), result: Ty::INDEX, ..Default::default() };
        self.rw.create_value(&c, self.before)
    }

    fn vscale(&mut self) -> ValueId {
        if let Some(v) = self.vscale {
            return v;
        }
        let res_ty = Ty::INDEX;
        let v = self.rw.create_value(&vector::VectorScaleOp { res: res_ty, ..Default::default() }, self.before);
        self.vscale = Some(v);
        v
    }

    /// `k * vscale`
    fn scaled(&mut self, k: i64) -> ValueId {
        // 同上游：先有 vscale 再建常量
        let vs = self.vscale();
        let c = self.index(k);
        self.rw.create_value(&arith::MulI { lhs: c, rhs: vs, result: Ty::INDEX, ..Default::default() }, self.before)
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.rw.create_value(&arith::AddI { lhs: a, rhs: b, result: Ty::INDEX, ..Default::default() }, self.before)
    }

    /// 下标各加 `k * vscale`（MLIR `addConstantScalableOffset`）
    fn offset(&mut self, idx: &[ValueId], ks: &[i64]) -> Vec<ValueId> {
        idx.iter().zip(ks).map(|(&i, &k)| {
            let o = self.scaled(k);
            self.add(i, o)
        }).collect()
    }

    /// 瓦片 `(row, col)` 的掩码（MLIR `extractSMEMask`）
    fn tile_mask(&mut self, mask: Option<ValueId>, s: &Split, row: i64, col: i64) -> Option<ValueId> {
        let m = mask?;
        let cm = self.rw.ssa().value(m).defining::<vector::CreateMaskOp>()?;
        let dims = self.offset(&cm.mask_dim_sizes, &[-row, -col]);
        let ty = Type::vector(&[s.m, s.m], &[true, true], Ty::I1);
        Some(self.rw.create_value(&vector::CreateMaskOp { mask_dim_sizes: dims, result: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, self.before))
    }
}

/// 改写 `o`（结果记进 `map`）；改写了、原 op 要删时为真
fn rewrite(rw: &mut Rewriter<'_, '_>, o: OpId, map: &mut IdMap<ValueId, Vec<ValueId>>) -> bool {
    let ssa = rw.ssa();
    if let Some(c) = ssa.op(o).get::<arith::Constant>() {
        let r = ssa.op(o).result(0);
        let Some(s) = Split::of(rw.ssa().cfg().interners().legacy_type(c.result)) else { return false };
        let value = match &c.value {
            AttrData::Builtin { name, body, .. } => AttrData::Builtin { name: name.clone(), body: body.clone(), ty: Some(s.tile.clone()) },
            _ => return false,
        };
        let h_result = rw.ssa().cfg().interners().legacy_ty(&s.tile);
        let t = rw.create_value(&arith::Constant { value, result: h_result, ..Default::default() }, o);
        map.insert(r, vec![t; s.count()]);
        return true;
    }
    if let Some(m) = ssa.op(o).get::<vector::MaskOp>() {
        let Some(&b) = ssa.region(m.mask_region).blocks().first() else { return false };
        let Some(inner) = ssa.block(b).first_op() else { return false };
        let Some(p) = ssa.op(inner).get::<vector::OuterProductOp>() else { return false };
        let r = ssa.op(o).result(0);
        return outer(rw, o, &p, Some(m.mask), r, map);
    }
    if let Some(p) = ssa.op(o).get::<vector::OuterProductOp>() {
        if ssa.op(o).parent_op().is_some_and(|q| ssa.op(q).is::<vector::MaskOp>()) {
            return false;
        }
        let r = ssa.op(o).result(0);
        return outer(rw, o, &p, None, r, map);
    }
    if let Some(r) = ssa.op(o).get::<vector::TransferReadOp>() {
        let Some(s) = Split::of(rw.ssa().cfg().interners().legacy_type(r.vector)) else { return false };
        let Some(identity) = permutation(&r.permutation_map) else { return false };
        let res = ssa.op(o).result(0);
        let mut at = At2 { rw, before: o, vscale: None };
        let mut tiles = Vec::new();
        for (row, col) in s.tiles(!identity) {
            let mask = at.tile_mask(r.mask.first().copied(), &s, row, col);
            let indices = at.offset(&r.indices, &[row, col]);
            let h10 = at.rw.ssa().cfg().interners().legacy_ty(&s.tile);
            let t = vector::TransferReadOp { indices, mask: mask.into_iter().collect(), vector: h10, ..r.clone() };
            tiles.push(at.rw.create_value(&t, o));
        }
        map.insert(res, tiles);
        return true;
    }
    if let Some(w) = ssa.op(o).get::<vector::TransferWriteOp>() {
        let Some(tiles) = map.get(&w.value_to_store).cloned() else { return false };
        let Some(s) = Split::of(ssa.value(w.value_to_store).ty()) else { return false };
        let Some(identity) = permutation(&w.permutation_map) else { return false };
        let mask = w.mask.first().copied();
        let small_mask = mask.is_none() || (s.rows <= 16 && s.cols <= 16);
        if w.result.is_empty() && identity && small_mask {
            store_loop(rw, o, &w, &s, &tiles);
            return true;
        }
        let mut at = At2 { rw, before: o, vscale: None };
        let mut dest = w.base;
        for ((row, col), &t) in s.tiles(!identity).iter().zip(&tiles) {
            let m = at.tile_mask(mask, &s, *row, *col);
            let indices = at.offset(&w.indices, &[*row, *col]);
            let nw = vector::TransferWriteOp { value_to_store: t, base: dest, indices, mask: m.into_iter().collect(), ..w.clone() };
            let n = at.rw.create(&nw, o);
            if !w.result.is_empty() {
                dest = at.rw.ssa().op(n).result(0);
            }
        }
        if !w.result.is_empty() {
            // 张量语义：最后一次写的结果顶替原结果（原 op 由 replace 删掉）
            rw.replace(o, &[dest]);
            return false;
        }
        return true;
    }
    if let Some(ret) = ssa.op(o).get::<func::Return>() {
        if !ret.operands.iter().any(|v| map.contains_key(v)) {
            return false;
        }
        let operands: Vec<ValueId> = ret.operands.iter().flat_map(|v| map.get(v).cloned().unwrap_or_else(|| vec![*v])).collect();
        rw.create(&func::Return { operands, ..Default::default() }, o);
        return true;
    }
    false
}

/// 外积按瓦片拆（MLIR `LegalizeVectorOuterProductOpsByDecomposition`）；`root` 是外积本身或包着它的 `vector.mask`
fn outer(rw: &mut Rewriter<'_, '_>, root: OpId, p: &vector::OuterProductOp, mask: Option<ValueId>, res: ValueId, map: &mut IdMap<ValueId, Vec<ValueId>>) -> bool {
    let Some(s) = Split::of(rw.ssa().cfg().interners().legacy_type(p.result)) else { return false };
    let acc: Vec<ValueId> = p.acc.first().and_then(|a| map.get(a).cloned()).unwrap_or_default();
    let slice = slice_type(&s);
    let mut at = At2 { rw, before: root, vscale: None };
    let mut tiles = Vec::new();
    for (k, (row, col)) in s.tiles(false).into_iter().enumerate() {
        let m = at.tile_mask(mask, &s, row, col);
        let pos = |x: i64| Attribute::of_int(i128::from(x), Ty::I64);
        let h9 = at.rw.ssa().cfg().interners().legacy_ty(&slice);
        let lhs = at.rw.create_value(&vector::ScalableExtractOp { source: p.lhs, pos: pos(row), result: h9, ..Default::default() }, root);
        let h8 = at.rw.ssa().cfg().interners().legacy_ty(&slice);
        let rhs = at.rw.create_value(&vector::ScalableExtractOp { source: p.rhs, pos: pos(col), result: h8, ..Default::default() }, root);
        let h7 = at.rw.ssa().cfg().interners().legacy_ty(&s.tile);
        let op = vector::OuterProductOp { lhs, rhs, acc: acc.get(k).copied().into_iter().collect(), kind: p.kind.clone(), result: h7, ..Default::default() };
        let inner = at.rw.create(&op, root);
        let v = at.rw.ssa().op(inner).result(0);
        let v = match m {
            None => v,
            Some(mask) => {
                let h6 = at.rw.ssa().cfg().interners().legacy_ty(&s.tile);
                let mo = at.rw.create(&vector::MaskOp { mask, results: vec![h6], ..Default::default() }, inner);
                let b = at.rw.add_block(at.rw.ssa().op(mo).region(0));
                let y = at.rw.create_at(&vector::YieldOp { operands: vec![v], ..Default::default() }, At::End(b));
                at.rw.move_before(inner, y);
                at.rw.ssa().op(mo).result(0)
            }
        };
        tiles.push(v);
    }
    map.insert(res, tiles);
    true
}

/// 多瓦片写 memref 改成按行的存循环（MLIR `LegalizeMultiTileTransferWriteAsStoreLoop`）
fn store_loop(rw: &mut Rewriter<'_, '_>, o: OpId, w: &vector::TransferWriteOp, s: &Split, tiles: &[ValueId]) {
    let mut at = At2 { rw, before: o, vscale: None };
    let lb = at.index(0);
    let ub = at.scaled(s.m);
    let step = at.index(1);
    let lp = at.rw.create(&scf::For { lower_bound: lb, upper_bound: ub, step, ..Default::default() }, o);
    let body = at.rw.add_block(at.rw.ssa().op(lp).region(0));
    let i = at.rw.add_arg(body, mlircontext::Ty::INDEX);
    let y = at.rw.create_at(&scf::YieldOp::default(), At::End(body));
    let mask = w.mask.first().copied();
    let slice_mask_ty = Type::vector(&[s.m], &[true], Ty::I1);
    let map1 = AffineMap::try_from(&w.permutation_map).ok().map(|m| AffineMap { dims: m.dims, syms: m.syms, results: m.results[1..].to_vec() });
    let in_bounds = match &w.in_bounds {
        AttrData::Array(xs) => AttrData::Array(xs[1..].to_vec()),
        a => a.clone(),
    };
    let mut at = At2 { rw: at.rw, before: y, vscale: at.vscale };
    for ((row, col), &t) in s.tiles(false).iter().zip(tiles) {
        let tile_row = at.scaled(*row);
        let tile_col = at.scaled(*col);
        let slice_idx = at.add(tile_row, i);
        let store_row = at.add(slice_idx, w.indices[0]);
        let store_col = at.add(tile_col, w.indices[1]);
        let slice_mask = mask.map(|m| {
            let mty = at.rw.ssa().value(m).ty();
            let row_ty = Type::vector(&mty.dims().map_or(vec![], |d| d[1..].to_vec()), &[true], Ty::I1);
            let e = vector::ExtractOp { source: m, dynamic_position: vec![slice_idx], static_position: Attribute::dense_i64(&[Dim::DYNAMIC]), result: at.rw.ssa().cfg().interners().legacy_ty(&row_ty), ..Default::default() };
            let sm = at.rw.create_value(&e, y);
            if row_ty == slice_mask_ty {
                sm
            } else {
                let pos = Attribute::of_int(i128::from(*col), Ty::I64);
                at.rw.create_value(&vector::ScalableExtractOp { source: sm, pos, result: at.rw.ssa().cfg().interners().legacy_ty(&slice_mask_ty), ..Default::default() }, y)
            }
        });
        let row_ty = slice_type(s);
        let e = vector::ExtractOp { source: t, dynamic_position: vec![i], static_position: Attribute::dense_i64(&[Dim::DYNAMIC]), result: at.rw.ssa().cfg().interners().legacy_ty(&row_ty), ..Default::default() };
        let slice = at.rw.create_value(&e, y);
        let nw = vector::TransferWriteOp {
            value_to_store: slice,
            base: w.base,
            indices: vec![store_row, store_col],
            mask: slice_mask.into_iter().collect(),
            permutation_map: map1.as_ref().map_or_else(|| w.permutation_map.clone(), Attribute::from),
            in_bounds: in_bounds.clone(),
            result: Vec::new(),
            ..Default::default()
        };
        at.rw.create(&nw, y);
    }
}

/// 合法的向量类型（MLIR `isLegalVectorType`）：可伸缩维都在定长维右边
fn legal_vector(t: Ty) -> bool {
    let Some(shape) = t.shape() else { return true };
    let mut fixed = false;
    for d in shape.iter().rev() {
        let scalable = matches!(d, Dim::Scalable(_));
        fixed |= !scalable;
        if fixed && scalable {
            return false;
        }
    }
    true
}

/// 从 SME 式（后两维可伸缩）的 `create_mask` 取一片：改成新的二维 `create_mask`，首维按下标是否落在掩码内取第二个
/// 尺寸或 0（MLIR `FoldExtractFromVectorOfSMELikeCreateMasks`）
struct FoldExtractFromSmeMask;

impl<'a> Rule<'a> for FoldExtractFromSmeMask {
    type Root = vector::ExtractOp;

    fn rewrite(&self, x: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(cm) = rw.ssa().value(x.source).defining::<vector::CreateMaskOp>() else { return false };
        let Some(shape) = rw.ssa().cfg().interners().legacy_type(x.result).shape() else { return false };
        if shape.iter().filter(|d| matches!(d, Dim::Scalable(_))).count() != 2 || cm.mask_dim_sizes.len() != 3 {
            return false;
        }
        let pos = x.static_position.ints().unwrap_or_default();
        if pos.len() != 1 {
            return false;
        }
        let front = cm.mask_dim_sizes[0];
        if rw.ssa().value(front).defining::<arith::Constant>().is_some() {
            return false;
        }
        let mut at = At2 { rw, before: op, vscale: None };
        let zero = at.index(0);
        let idx = if pos[0] == Dim::DYNAMIC { x.dynamic_position[0] } else { at.index(pos[0]) };
        let cmp = arith::CmpI { predicate: arith::CmpIPredicate::slt, lhs: idx, rhs: front, result: Ty::I1, ..Default::default() };
        let inside = at.rw.create_value(&cmp, op);
        let sel = at.rw.create_value(&arith::Select { condition: inside, true_value: cm.mask_dim_sizes[1], false_value: zero, result: Ty::INDEX, ..Default::default() }, op);
        let m = at.rw.create_value(&vector::CreateMaskOp { mask_dim_sizes: vec![sel, cm.mask_dim_sizes[2]], result: x.result.clone(), ..Default::default() }, op);
        at.rw.replace(op, &[m]);
        true
    }
}

/// 扩展的种类（`arith.extsi` / `extui` / `extf`）与源
fn ext_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(u8, ValueId)> {
    let val = ssa.value(v);
    if let Some(e) = val.defining::<arith::ExtSI>() {
        return Some((0, e.input));
    }
    if let Some(e) = val.defining::<arith::ExtUI>() {
        return Some((1, e.input));
    }
    val.defining::<arith::ExtF>().map(|e| (2, e.input))
}

/// 不合法的转置挪到内存（MLIR `LiftIllegalVectorTransposeToMemory`）
struct LiftIllegalTranspose;

impl<'a> Rule<'a> for LiftIllegalTranspose {
    type Root = vector::TransposeOp;

    fn rewrite(&self, t: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src_ty = rw.ssa().value(t.vector).ty();
        if legal_vector(src_ty) || !legal_vector(rw.ssa().cfg().interners().legacy_type(t.result)) {
            return false;
        }
        let ext = ext_of(rw.ssa(), t.vector);
        let read_v = ext.map_or(t.vector, |(_, s)| s);
        let Some(read) = rw.ssa().value(read_v).defining::<vector::TransferReadOp>() else { return false };
        if permutation(&read.permutation_map) != Some(true) {
            return false;
        }
        let Some(perm) = t.permutation.ints() else { return false };
        let perm: Vec<usize> = perm.iter().map(|&p| p as usize).collect();
        let Some(rshape) = rw.ssa().cfg().interners().legacy_type(read.vector).shape().map(<[Dim]>::to_vec) else { return false };
        let base_ty = rw.ty_of(read.base);
        let rank = rshape.len();
        let mut at = At2 { rw, before: op, vscale: None };
        let zero = at.index(0);
        let one = at.index(1);
        let sizes: Vec<ValueId> = rshape
            .iter()
            .map(|d| match *d {
                Dim::Scalable(n) => {
                    let c = at.index(n);
                    let vs = at.rw.create_value(&vector::VectorScaleOp { res: Ty::INDEX, ..Default::default() }, op);
                    at.rw.create_value(&arith::MulI { lhs: vs, rhs: c, result: Ty::INDEX, ..Default::default() }, op)
                }
                Dim::Static(n) => at.index(n),
                Dim::Dynamic => at.index(0),
            })
            .collect();
        let dyns = vec![Dim::DYNAMIC; rank];
        let Some(sub_ty) = ViewTypes::subview(base_ty, &dyns, &dyns, &dyns, &dyns) else { return false };
        let sub = mlirformat::dialects::memref::SubViewOp {
            source: read.base,
            offsets: read.indices.clone(),
            sizes,
            strides: vec![one; rank],
            static_offsets: Attribute::dense_i64(&dyns),
            static_sizes: Attribute::dense_i64(&dyns),
            static_strides: Attribute::dense_i64(&dyns),
            result: at.rw.ssa().cfg().interners().legacy_ty(&sub_ty),
            ..Default::default()
        };
        let sub = at.rw.create_value(&sub, op);
        let mask = read.mask.first().map(|&m| {
            let mty = at.rw.ssa().value(m).ty();
            let ms = mty.shape().map(<[Dim]>::to_vec).unwrap_or_default();
            let pd: Vec<i64> = perm.iter().map(|&p| match ms[p] { Dim::Static(n) | Dim::Scalable(n) => n, Dim::Dynamic => Dim::DYNAMIC }).collect();
            let ps: Vec<bool> = perm.iter().map(|&p| matches!(ms[p], Dim::Scalable(_))).collect();
            let rt = Type::vector(&pd, &ps, Ty::I1);
            at.rw.create_value(&vector::TransposeOp { vector: m, permutation: t.permutation.clone(), result: at.rw.ssa().cfg().interners().legacy_ty(&rt), ..Default::default() }, op)
        });
        let Some(tr_ty) = ViewTypes::transposed(&sub_ty, &perm) else { return false };
        let pmap = AffineMap { dims: rank as u32, syms: 0, results: perm.iter().map(|&p| AffineExpr::Dim(p as u32)).collect() };
        let h2 = at.rw.ssa().cfg().interners().legacy_ty(&tr_ty);
        let tr = at.rw.create_value(&mlirformat::dialects::memref::TransposeOp { in_: sub, permutation: Attribute::from(&pmap), result: h2, ..Default::default() }, op);
        let in_bounds = match &read.in_bounds {
            AttrData::Array(xs) if xs.len() == rank => AttrData::Array(perm.iter().map(|&p| xs[p].clone()).collect()),
            a => a.clone(),
        };
        let legal_ty = {
            let mut v = at.rw.ssa().cfg().interners().legacy_type(t.result).clone();
            if let TypeData::Shaped(s) = &mut v {
                let h7 = at.rw.ssa().cfg().interners().legacy_type(read.vector).clone();
                s.elem = alloc::boxed::Box::new(h7.element_type().clone().into_static());
            }
            v
        };
        let h6 = at.rw.ssa().cfg().interners().legacy_ty(&legal_ty);
        let nr = vector::TransferReadOp { base: tr, indices: vec![zero; rank], mask: mask.into_iter().collect(), in_bounds, vector: h6, ..read.clone() };
        let v = at.rw.create_value(&nr, op);
        let v = match ext {
            None => v,
            Some((0, _)) => at.rw.create_value(&arith::ExtSI { input: v, out: t.result, ..Default::default() }, op),
            Some((1, _)) => at.rw.create_value(&arith::ExtUI { input: v, out: t.result, ..Default::default() }, op),
            Some(_) => at.rw.create_value(&arith::ExtF { input: v, out: t.result, ..Default::default() }, op),
        };
        at.rw.replace(op, &[v]);
        true
    }
}

/// 合法源的不合法二维转置直接写出：逐片插进 SME 瓦片再按转置映射写（MLIR `LowerIllegalTransposeStoreViaZA`）
struct TransposeStoreViaZa;

impl<'a> Rule<'a> for TransposeStoreViaZa {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, w: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mask = w.mask.first().copied();
        if !mask_ok(rw.ssa(), mask) || permutation(&w.permutation_map) != Some(true) {
            return false;
        }
        let Some(t) = rw.ssa().value(w.value_to_store).defining::<vector::TransposeOp>() else { return false };
        let src_ty = rw.ssa().value(t.vector).ty();
        let (Some(src), Some(res)) = (src_ty.shape().map(<[Dim]>::to_vec), rw.ssa().cfg().interners().legacy_type(t.result).shape().map(<[Dim]>::to_vec)) else { return false };
        if res.len() != 2 || !legal_vector(src_ty) || legal_vector(rw.ssa().cfg().interners().legacy_type(t.result)) {
            return false;
        }
        let elem = rw.ssa().cfg().interners().legacy_type(t.result).element_type().clone().into_static();
        let bits = match &elem {
            TypeData::Integer { width, .. } => i64::from(*width),
            TypeData::Float(FloatKind::F16 | FloatKind::BF16) => 16,
            Ty::F32 => 32,
            Ty::F64 => 64,
            _ => return false,
        };
        let m = 128 / bits;
        let rows = match src[0] { Dim::Static(n) => n, _ => return false };
        let cols = match src[1] { Dim::Scalable(n) | Dim::Static(n) => n, Dim::Dynamic => return false };
        if rows <= 1 || cols % m != 0 {
            return false;
        }
        let tile_ty = Type::vector(&[m, m], &[true, true], elem.clone());
        let slice_ty = Type::vector(&[m], &[true], elem.clone());
        let row_ty = Type::vector(&[cols], &[true], elem.clone());
        let per = rows.min(m);
        let tmap = AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(1), AffineExpr::Dim(0)] };
        let mut at = At2 { rw, before: op, vscale: None };
        let tile = at.rw.ssa().cfg().interners().legacy_ty(&tile_ty);
        let undef = at.rw.create_value(&arm::SmeGetTileOp { tile, ..Default::default() }, op);
        let nslices = at.index(per);
        let cm = mask.and_then(|mk| at.rw.ssa().value(mk).defining::<vector::CreateMaskOp>());
        let mut dest = w.base;
        let mut r = 0;
        while r < rows {
            let mut c = 0;
            while c < cols {
                let mut tile = undef;
                for d in 0..per {
                    let h5 = at.rw.ssa().cfg().interners().legacy_ty(&row_ty);
                    let e = vector::ExtractOp { source: t.vector, static_position: Attribute::dense_i64(&[d + r]), result: h5, ..Default::default() };
                    let mut v = at.rw.create_value(&e, op);
                    if row_ty != slice_ty {
                        let pos = Attribute::of_int(c as i128, Ty::I64);
                        let h4 = at.rw.ssa().cfg().interners().legacy_ty(&slice_ty);
                        v = at.rw.create_value(&vector::ScalableExtractOp { source: v, pos, result: h4, ..Default::default() }, op);
                    }
                    let h3 = at.rw.ssa().cfg().interners().legacy_ty(&tile_ty);
                    let ins = vector::InsertOp { value_to_store: v, dest: tile, static_position: Attribute::dense_i64(&[d]), result: h3, ..Default::default() };
                    tile = at.rw.create_value(&ins, op);
                }
                let trow = at.scaled(c);
                let tcol = at.index(r);
                let (mrows, mcols) = match &cm {
                    Some(cm) => {
                        let mr = at.rw.create_value(&arith::SubI { lhs: cm.mask_dim_sizes[0], rhs: trow, result: Ty::INDEX, ..Default::default() }, op);
                        let mc = at.rw.create_value(&arith::SubI { lhs: cm.mask_dim_sizes[1], rhs: tcol, result: Ty::INDEX, ..Default::default() }, op);
                        let mc = at.rw.create_value(&index::MinSOp { lhs: mc, rhs: nslices, result: Ty::INDEX, ..Default::default() }, op);
                        (mr, mc)
                    }
                    None => (at.scaled(m), nslices),
                };
                let mty = Type::vector(&[m, m], &[true, true], Ty::I1);
                let h2 = at.rw.ssa().cfg().interners().legacy_ty(&mty);
                let sub_mask = at.rw.create_value(&vector::CreateMaskOp { mask_dim_sizes: vec![mrows, mcols], result: h2, ..Default::default() }, op);
                let drow = at.add(trow, w.indices[0]);
                let dcol = at.add(tcol, w.indices[1]);
                let nw = vector::TransferWriteOp { value_to_store: tile, base: dest, indices: vec![drow, dcol], mask: vec![sub_mask], permutation_map: Attribute::from(&tmap), ..w.clone() };
                let n = at.rw.create(&nw, op);
                if !w.result.is_empty() {
                    dest = at.rw.ssa().op(n).result(0);
                }
                c += m;
            }
            r += per;
        }
        if w.result.is_empty() {
            at.rw.erase(op);
        } else {
            at.rw.replace(op, &[dest]);
        }
        true
    }
}

/// 列读 `vector<[n]x1xT>` 改成逐元素读的循环（MLIR `LowerColumnTransferReadToLoops`）
struct ColumnReadToLoop;

impl<'a> Rule<'a> for ColumnReadToLoop {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, r: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let base_ty = rw.ssa().value(r.base).ty();
        if base_ty.shaped().is_none_or(|s| s.kind != mlircontext::ShapedKind::MemRef) {
            return false;
        }
        let Some(shape) = rw.ssa().cfg().interners().legacy_type(r.vector).shape().map(<[Dim]>::to_vec) else { return false };
        let [Dim::Scalable(n), Dim::Static(1)] = shape[..] else { return false };
        let elem = rw.ssa().cfg().interners().legacy_type(r.vector).element_type().clone().into_static();
        let col_ty = Type::vector(&[n], &[true], elem.clone());
        let mut at = At2 { rw, before: op, vscale: None };
        let lb = at.index(0);
        let ub = at.scaled(n);
        let step = at.index(1);
        let zero = if matches!(elem, TypeData::Float(_)) { "0.000000e+00" } else { "0" };
        let init_v = AttrData::Builtin { name: Str::from("dense"), body: Str::Owned(alloc::format!("<{zero}>")), ty: Some(col_ty.clone()) };
        let h1 = at.rw.ssa().cfg().interners().legacy_ty(&col_ty);
        let init = at.rw.create_value(&arith::Constant { value: init_v, result: h1, ..Default::default() }, op);
        let col_h = at.rw.ssa().cfg().interners().legacy_ty(&col_ty);
        let lp = at.rw.create(&scf::For { lower_bound: lb, upper_bound: ub, step, init_args: vec![init], results: vec![col_h], ..Default::default() }, op);
        let body = at.rw.add_block(at.rw.ssa().op(lp).region(0));
        let iv = at.rw.add_arg(body, mlircontext::Ty::INDEX);
        let h_ty = at.rw.ssa().cfg().interners().legacy_ty(&col_ty);
        let acc = at.rw.add_arg(body, h_ty);
        let y = at.rw.create_at(&scf::YieldOp::default(), At::End(body));
        let mut inner = At2 { rw: at.rw, before: y, vscale: None };
        let i0 = inner.add(iv, r.indices[0]);
        let h1 = inner.rw.ssa().cfg().interners().legacy_ty(&elem);
        let ld = memref::LoadOp { memref: r.base, indices: vec![i0, r.indices[1]], result: h1, ..Default::default() };
        let x = inner.rw.create_value(&ld, y);
        let h1 = inner.rw.ssa().cfg().interners().legacy_ty(&col_ty);
        let ins = vector::InsertOp { value_to_store: x, dest: acc, dynamic_position: vec![iv], static_position: Attribute::dense_i64(&[Dim::DYNAMIC]), result: h1, ..Default::default() };
        let nv = inner.rw.create_value(&ins, y);
        inner.rw.update(y, &scf::YieldOp { results: vec![nv], ..Default::default() });
        let out = inner.rw.ssa().op(lp).result(0);
        let sc = inner.rw.create_value(&vector::ShapeCastOp { source: out, result: r.vector.clone(), ..Default::default() }, op);
        inner.rw.replace(op, &[sc]);
        true
    }
}
