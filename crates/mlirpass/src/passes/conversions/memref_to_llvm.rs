//! `MemRefToLlvm`：memref 方言 → llvm 方言（对应 MLIR 的 `-finalize-memref-to-llvm`）。
//!
//! 有秩 memref 换成描述符 `!llvm.struct<(ptr, ptr, iN, array<R x iN>, array<R x iN>)>`（[`LlvmTypes::descriptor`]）：
//! 分配的指针、对齐的指针、偏移、各维大小、各维步长。类型里静态已知的大小 / 步长 / 偏移直接用常量，其余从描述符取。
//!
//! - `alloca` → `llvm.alloca`；`alloc` → `malloc`（给了对齐时多分配对齐字节数再向上对齐），`dealloc` → `free`；
//!   只支持恒等布局。元素字节数用 `getelementptr null[n]` 再 `ptrtoint` 求（不依赖数据布局）。
//! - `load` / `store` / `prefetch` / `atomic_rmw`：地址 = `getelementptr 对齐指针[偏移 + Σ 下标 × 步长]`。
//! - `dim`（常量维号）、`rank`、`extract_aligned_pointer_as_index`、`extract_strided_metadata`、`reinterpret_cast`、
//!   `cast` / `memory_space_cast`（描述符不变）、`assume_alignment`（去掉假设，结果即操作数）。
//! - `copy`：两边都是恒等布局时 `llvm.intr.memcpy`。
//! - `global` → `llvm.mlir.global`（嵌套 `!llvm.array`；私有为 `private` 链接），`get_global` → `llvm.mlir.addressof`。
//!
//! 不转（留下报错）：`view`、`realloc`、`reshape`、`generic_atomic_rmw`、`alloca_scope`、`dma_*`、非恒等的仿射布局、
//! 无秩 memref，以及需先由 [`super::ExpandStridedMetadata`] 展开的 `subview` / `expand_shape` / `collapse_shape` / `transpose`。
//!
//! 任务拆分：每个函数一个任务，经 `exec` 并行（[`Split::run_with`]）；各任务交回用到的 `malloc` / `free`，
//! 外层合并后统一往模块里加声明；模块级的 `memref.global` 在外层原地转。

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, Extended, IntoStatic, OpId, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{llvm, memref};
use mlirformat::{At, Exec, SsaCfg};

use super::func_to_llvm::position;
use super::{Build, LlvmTypes, Split};
use crate::{Pass, PassCx, PassError};

/// memref → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct MemRefToLlvm {
    types: LlvmTypes,
}

impl MemRefToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types }
    }
}

/// 用到的运行时函数（`malloc` / `free`）
type Needed = BTreeSet<&'static str>;

impl Pass for MemRefToLlvm {
    fn name(&self) -> &str {
        "finalize-memref-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        let needed = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = self.work(cx, ssa, root, skip);
            for k in kids {
                need.extend(k);
            }
            Ok(need)
        })?;
        self.declare(cx, ssa, op, &needed);
        if let Some(o) = Split::ops_within(ssa, op, &[]).into_iter().find(|&o| ssa.name(o).starts_with("memref.")) {
            return Err(PassError::new(name, alloc::format!("`{}` 没能转换", ssa.name(o))));
        }
        Ok(())
    }
}

/// 类型里静态已知的布局：各维大小、步长、偏移（未知为 `None`）与元素类型
struct Layout {
    sizes: Vec<Option<i64>>,
    strides: Vec<Option<i64>>,
    offset: Option<i64>,
    elem: Type<'static>,
    identity: bool,
}

impl Layout {
    fn of(t: &LlvmTypes, ty: &Type<'_>) -> Option<Self> {
        let Type::Shaped(s) = ty else { return None };
        if s.kind != ShapedKind::MemRef {
            return None;
        }
        let known = |n: i64| (n != Dim::DYNAMIC).then_some(n);
        let sizes: Vec<Option<i64>> = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect();
        let (strides, offset, identity) = match s.layout() {
            Some(l) if !l.is_identity_map() => {
                let sl = s.strided()?;
                (sl.strides.iter().map(|&n| known(n)).collect(), known(sl.offset), false)
            }
            _ => {
                // 恒等布局：行主序，某维之后有动态大小则该维步长未知
                let mut st = alloc::vec![None; sizes.len()];
                let mut acc = Some(1i64);
                for i in (0..sizes.len()).rev() {
                    st[i] = acc;
                    acc = match (acc, sizes[i]) {
                        (Some(a), Some(n)) => Some(a * n),
                        _ => None,
                    };
                }
                (st, Some(0), true)
            }
        };
        if matches!(*s.elem, Type::Shaped(_)) {
            return None;
        }
        Some(Self { sizes, strides, offset, elem: t.convert(&s.elem), identity })
    }
}

/// 在 `at` 处读写描述符、做 `iN` 运算的小工具
struct Desc<'x, 's, 'a> {
    b: &'x mut Build<'s, 'a>,
    t: LlvmTypes,
    at: At,
}

impl<'x, 's, 'a> Desc<'x, 's, 'a> {
    fn int(&mut self, v: i64) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(res.clone()) }, res, ..Default::default() }, self.at)
    }

    fn get(&mut self, d: ValueId, pos: &[i64], res: Type<'static>) -> ValueId {
        self.b.value(&llvm::ExtractValueOp { container: d, position: position(pos), res, ..Default::default() }, self.at)
    }

    fn set(&mut self, d: ValueId, pos: &[i64], v: ValueId) -> ValueId {
        let res = self.b.ty(d);
        self.b.value(&llvm::InsertValueOp { container: d, value: v, position: position(pos), res, ..Default::default() }, self.at)
    }

    fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::AddOp { lhs, rhs, res, ..Default::default() }, self.at)
    }

    fn mul(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::MulOp { lhs, rhs, res, ..Default::default() }, self.at)
    }

    /// `index` 值转成 `iN`
    fn idx(&mut self, v: ValueId) -> ValueId {
        let ty = self.t.index();
        self.b.cast_to(v, &ty, self.at)
    }

    /// memref 值的描述符
    fn desc(&mut self, m: ValueId) -> Option<(ValueId, Layout)> {
        let ty = self.b.ty(m);
        let lay = Layout::of(&self.t, &ty)?;
        let to = self.t.descriptor(lay.sizes.len());
        Some((self.b.cast_to(m, &to, self.at), lay))
    }

    fn offset(&mut self, d: ValueId, lay: &Layout) -> ValueId {
        match lay.offset {
            Some(o) => self.int(o),
            None => self.get(d, &[2], self.t.index()),
        }
    }

    fn size(&mut self, d: ValueId, lay: &Layout, i: usize) -> ValueId {
        match lay.sizes[i] {
            Some(n) => self.int(n),
            None => self.get(d, &[3, i as i64], self.t.index()),
        }
    }

    fn stride(&mut self, d: ValueId, lay: &Layout, i: usize) -> ValueId {
        match lay.strides[i] {
            Some(n) => self.int(n),
            None => self.get(d, &[4, i as i64], self.t.index()),
        }
    }

    /// `getelementptr base[idx]`（元素类型 `elem`）
    fn gep(&mut self, base: ValueId, idx: ValueId, elem: &Type<'static>) -> ValueId {
        self.b.value(
            &llvm::GEPOp {
                base,
                dynamic_indices: alloc::vec![idx],
                raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from("-2147483648")].into_boxed_slice() },
                elem_type: Attribute::Type(elem.clone()),
                res: self.t.ptr(),
                ..Default::default()
            },
            self.at,
        )
    }

    /// 元素地址，同 MLIR `getStridedElementPtr`：基址 = 对齐指针（偏移非 0 时再 `gep 偏移`，即 `bufferPtr`），
    /// 有下标时再 `gep Σ 下标 × 步长`（步长为 1 不乘）；没有下标就是基址
    fn address(&mut self, d: ValueId, lay: &Layout, indices: &[ValueId]) -> ValueId {
        let elem = lay.elem.clone();
        let mut base = self.get(d, &[1], self.t.ptr());
        if lay.offset != Some(0) {
            let off = self.offset(d, lay);
            base = self.gep(base, off, &elem);
        }
        let mut acc: Option<ValueId> = None;
        for (i, &x) in indices.iter().enumerate() {
            let x = self.idx(x);
            let term = if lay.strides[i] == Some(1) {
                x
            } else {
                let s = self.stride(d, lay, i);
                self.mul(x, s)
            };
            acc = Some(match acc {
                Some(a) => self.add(a, term),
                None => term,
            });
        }
        match acc {
            Some(idx) => self.gep(base, idx, &elem),
            None => base,
        }
    }

    /// 新描述符：分配 / 对齐指针、偏移、各维大小与步长
    fn build(&mut self, rank: usize, allocated: ValueId, aligned: ValueId, offset: ValueId, sizes: &[ValueId], strides: &[ValueId]) -> ValueId {
        let ty = self.t.descriptor(rank);
        let mut d = self.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, self.at);
        d = self.set(d, &[0], allocated);
        d = self.set(d, &[1], aligned);
        d = self.set(d, &[2], offset);
        for (i, &s) in sizes.iter().enumerate() {
            d = self.set(d, &[3, i as i64], s);
        }
        for (i, &s) in strides.iter().enumerate() {
            d = self.set(d, &[4, i as i64], s);
        }
        d
    }

    /// 行主序的各维大小（静态取常量，动态依次取 `dynamic`）与步长，及元素总数
    fn shape(&mut self, lay: &Layout, dynamic: &[ValueId]) -> (Vec<ValueId>, Vec<ValueId>, ValueId) {
        let mut dyn_it = dynamic.iter();
        let mut sizes = Vec::with_capacity(lay.sizes.len());
        for s in &lay.sizes {
            let v = match s {
                Some(n) => self.int(*n),
                None => {
                    let v = *dyn_it.next().expect("动态大小个数对得上");
                    self.idx(v)
                }
            };
            sizes.push(v);
        }
        let mut strides = Vec::with_capacity(sizes.len());
        let mut acc = self.int(1);
        for i in (0..sizes.len()).rev() {
            strides.push(acc);
            acc = self.mul(acc, sizes[i]);
        }
        strides.reverse();
        (sizes, strides, acc)
    }

    /// `n` 个 `elem` 的字节数：`ptrtoint(getelementptr null[n])`
    fn bytes(&mut self, n: ValueId, elem: &Type<'static>) -> ValueId {
        let ptr = self.t.ptr();
        let null = self.b.value(&llvm::ZeroOp { res: ptr, ..Default::default() }, self.at);
        let g = self.gep(null, n, elem);
        let res = self.t.index();
        self.b.value(&llvm::PtrToIntOp { arg: g, res, ..Default::default() }, self.at)
    }
}

impl MemRefToLlvm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 memref op，交回用到的运行时函数
    fn work(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Needed {
        let mut need = Needed::new();
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.name(o).starts_with("memref.")).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            if !b.ssa.contains(o) {
                continue;
            }
            let mut d = Desc { b: &mut b, t: self.types, at: At::Before(o) };
            let done = self.one(&mut d, o, &mut need);
            if done == Some(true) {
                b.ssa.erase(o);
            }
        }
        need
    }

    /// 转一个 op：`Some(true)` 已换好、原 op 待删；`Some(false)` 已自己替换掉；`None` 不转
    fn one(&self, d: &mut Desc<'_, '_, '_>, o: OpId, need: &mut Needed) -> Option<bool> {
        let t = self.types;
        if let Some(x) = d.b.ssa.get::<memref::LoadOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let p = d.address(m, &lay, &x.indices);
            let res = lay.elem.clone();
            let v = d.b.value(&llvm::LoadOp { addr: p, res, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::StoreOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let p = d.address(m, &lay, &x.indices);
            let elem = lay.elem.clone();
            let value = d.b.cast_to(x.value, &elem, d.at);
            d.b.op(&llvm::StoreOp { value, addr: p, ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::AllocaOp>(o) {
            let lay = Layout::of(&t, &x.memref)?;
            if !lay.identity {
                return None;
            }
            let (sizes, strides, total) = d.shape(&lay, &x.dynamic_sizes);
            let res = t.ptr();
            let p = d.b.value(&llvm::AllocaOp { array_size: total, alignment: x.alignment.clone(), elem_type: Attribute::Type(lay.elem.clone()), res, ..Default::default() }, d.at);
            let zero = d.int(0);
            let v = d.build(lay.sizes.len(), p, p, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::AllocOp>(o) {
            let lay = Layout::of(&t, &x.memref)?;
            if !lay.identity {
                return None;
            }
            let (sizes, strides, total) = d.shape(&lay, &x.dynamic_sizes);
            let mut bytes = d.bytes(total, &lay.elem);
            let align = x.alignment.as_ref().and_then(|a| match a {
                Attribute::Int { lit, .. } => lit.parse::<i64>().ok(),
                _ => None,
            });
            if let Some(a) = align {
                let extra = d.int(a);
                bytes = d.add(bytes, extra);
            }
            let ptr = t.ptr();
            let call = d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![bytes],
                    callee: Some(Attribute::SymbolRef(alloc::vec![Str::from("malloc")])),
                    op_bundle_sizes: mlirformat::segment_sizes("op_bundle_sizes", &[]).value.expect("一个 dense array"),
                    result: alloc::vec![ptr.clone()],
                    ..Default::default()
                },
                d.at,
            );
            need.insert("malloc");
            let allocated = d.b.ssa.result(call, 0);
            let aligned = match align {
                Some(a) => {
                    // (p + a - 1) & -a
                    let res = t.index();
                    let pi = d.b.value(&llvm::PtrToIntOp { arg: allocated, res: res.clone(), ..Default::default() }, d.at);
                    let bump = d.int(a - 1);
                    let s = d.add(pi, bump);
                    let mask = d.int(-a);
                    let m = d.b.value(&llvm::AndOp { lhs: s, rhs: mask, res, ..Default::default() }, d.at);
                    d.b.value(&llvm::IntToPtrOp { arg: m, res: ptr, ..Default::default() }, d.at)
                }
                None => allocated,
            };
            let zero = d.int(0);
            let v = d.build(lay.sizes.len(), allocated, aligned, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::DeallocOp>(o) {
            let (m, _) = d.desc(x.memref)?;
            let p = d.get(m, &[0], t.ptr());
            d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![p],
                    callee: Some(Attribute::SymbolRef(alloc::vec![Str::from("free")])),
                    op_bundle_sizes: mlirformat::segment_sizes("op_bundle_sizes", &[]).value.expect("一个 dense array"),
                    ..Default::default()
                },
                d.at,
            );
            need.insert("free");
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::DimOp>(o) {
            let i = const_index(d.b.ssa, x.index)?;
            let (m, lay) = d.desc(x.source)?;
            let v = d.size(m, &lay, i);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::RankOp>(o) {
            let lay = Layout::of(&t, &d.b.ty(x.memref))?;
            let v = d.int(lay.sizes.len() as i64);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ExtractAlignedPointerAsIndexOp>(o) {
            let (m, _) = d.desc(x.source)?;
            let p = d.get(m, &[1], t.ptr());
            let res = t.index();
            let v = d.b.value(&llvm::PtrToIntOp { arg: p, res, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ExtractStridedMetadataOp>(o) {
            let (m, lay) = d.desc(x.source)?;
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let zero = d.int(0);
            let base = d.build(0, allocated, aligned, zero, &[], &[]);
            let mut vs = alloc::vec![base, d.offset(m, &lay)];
            for i in 0..lay.sizes.len() {
                vs.push(d.size(m, &lay, i));
            }
            for i in 0..lay.sizes.len() {
                vs.push(d.stride(m, &lay, i));
            }
            self.finish_all(d, o, &vs);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ReinterpretCastOp>(o) {
            let (m, _) = d.desc(x.source)?;
            let out = Layout::of(&t, &x.result)?;
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let offset = mixed(d, &x.static_offsets, &x.offsets).into_iter().next()?;
            let sizes = mixed(d, &x.static_sizes, &x.sizes);
            let strides = mixed(d, &x.static_strides, &x.strides);
            let v = d.build(out.sizes.len(), allocated, aligned, offset, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::CastOp>(o) {
            let (m, lay) = d.desc(x.source)?;
            let out = Layout::of(&t, &x.dest)?;
            if out.sizes.len() != lay.sizes.len() {
                return None;
            }
            self.finish(d, o, m);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::MemorySpaceCastOp>(o) {
            let (m, _) = d.desc(x.source)?;
            self.finish(d, o, m);
            return Some(false);
        }
        // 同 MLIR：`llvm.intr.assume(true) ["align"(基址, 对齐)]`，结果就是原 memref
        if let Some(x) = d.b.ssa.get::<memref::AssumeAlignmentOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let ptr = d.address(m, &lay, &[]);
            let cond = d.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from("true"), ty: Some(Type::I1) }, res: Type::I1, ..Default::default() }, d.at);
            let align: i64 = match &x.alignment {
                Attribute::Int { lit, .. } => lit.parse().ok()?,
                _ => return None,
            };
            let align = d.int(align);
            d.b.op(
                &llvm::AssumeOp {
                    cond,
                    op_bundle_operands: alloc::vec![ptr, align],
                    op_bundle_sizes: mlirformat::segment_sizes("op_bundle_sizes", &[2]).value.expect("一个 dense array"),
                    op_bundle_tags: Some(Attribute::Array(alloc::vec![Attribute::Str { lit: Str::from("align"), ty: None }])),
                    ..Default::default()
                },
                d.at,
            );
            d.b.ssa.replace_op(o, &[x.memref]);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::CopyOp>(o) {
            let (s, sl) = d.desc(x.source)?;
            let (g, tl) = d.desc(x.target)?;
            if !sl.identity || !tl.identity {
                return None;
            }
            let mut total = d.int(1);
            for i in 0..sl.sizes.len() {
                let n = d.size(s, &sl, i);
                total = d.mul(total, n);
            }
            let bytes = d.bytes(total, &sl.elem);
            let src = d.address(s, &sl, &[]);
            let dst = d.address(g, &tl, &[]);
            d.b.op(&llvm::MemcpyOp { dst, src, len: bytes, is_volatile: Attribute::Int { lit: Str::from("false"), ty: Some(Type::I1) }, ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::PrefetchOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let addr = d.address(m, &lay, &x.indices);
            let flag = |a: &Attribute<'_>| -> Attribute<'static> {
                let v = match a {
                    Attribute::Bool(true) => "1",
                    Attribute::Bool(false) => "0",
                    Attribute::Int { lit, .. } => if &**lit == "true" { "1" } else if &**lit == "false" { "0" } else { lit },
                    _ => "0",
                };
                Attribute::Int { lit: Str::from(String::from(v)), ty: Some(Type::int(32)) }
            };
            d.b.op(&llvm::Prefetch { addr, rw: flag(&x.is_write), hint: flag(&x.locality_hint), cache: flag(&x.is_data_cache), ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::AtomicRMWOp>(o) {
            use llvm::AtomicBinOp as L;
            use memref::AtomicRMWKind as K;
            let bin_op = match x.kind {
                K::addf => L::Fadd,
                K::addi => L::Add,
                K::andi => L::And,
                K::assign => L::Xchg,
                K::maxs => L::Max,
                K::maxu => L::Umax,
                K::mins => L::Min,
                K::minu => L::Umin,
                K::ori => L::Or,
                K::xori => L::Xor,
                K::maxnumf => L::Fmax,
                K::minnumf => L::Fmin,
                _ => return None,
            };
            let (m, lay) = d.desc(x.memref)?;
            let ptr = d.address(m, &lay, &x.indices);
            let elem = lay.elem.clone();
            let val = d.b.cast_to(x.value, &elem, d.at);
            let v = d.b.value(&llvm::AtomicRMWOp { ptr, val, bin_op, ordering: llvm::AtomicOrdering::AcqRel, res: elem, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::GetGlobalOp>(o) {
            let lay = Layout::of(&t, &x.result)?;
            let p = d.b.value(&llvm::AddressOfOp { global_name: x.name.clone(), res: t.ptr(), ..Default::default() }, d.at);
            let (sizes, strides, _) = d.shape(&lay, &[]);
            let zero = d.int(0);
            let v = d.build(lay.sizes.len(), p, p, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::GlobalOp>(o) {
            let lay = Layout::of(&t, &x.type_)?;
            let mut global_type = lay.elem.clone();
            for n in lay.sizes.iter().rev() {
                global_type = mlirformat::fixed_type(&alloc::format!("!llvm.array<{} x {global_type}>", (*n)?));
            }
            let linkage = if x.sym_visibility.as_deref() == Some("private") { "private" } else { "external" };
            let value = match &x.initial_value {
                None | Some(Attribute::Unit) => None,
                Some(Attribute::Builtin { name, body, ty }) => Some(Attribute::Builtin {
                    name: name.clone().into_static(),
                    body: body.clone().into_static(),
                    ty: ty.as_ref().map(|ty| match ty {
                        Type::Shaped(s) => ty.with_element(t.convert(&s.elem)).into_static(),
                        _ => t.convert(ty),
                    }),
                }),
                Some(a) => Some(a.clone().into_static()),
            };
            d.b.op(
                &llvm::GlobalOp {
                    global_type,
                    constant: x.constant,
                    sym_name: x.sym_name.clone(),
                    linkage: Attribute::Extended {
                        ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from(alloc::format!("<{linkage}>"))), params: Vec::new() }),
                        ty: None,
                    },
                    value,
                    alignment: x.alignment.clone(),
                    ..Default::default()
                },
                d.at,
            );
            return Some(true);
        }
        None
    }

    /// 用描述符 / 值 `v` 替换 `o` 的单个结果（类型不同的转回原类型）
    fn finish(&self, d: &mut Desc<'_, '_, '_>, o: OpId, v: ValueId) {
        self.finish_all(d, o, &[v]);
    }

    fn finish_all(&self, d: &mut Desc<'_, '_, '_>, o: OpId, vs: &[ValueId]) {
        let olds = d.b.ssa.results(o).to_vec();
        let news: Vec<ValueId> = olds
            .iter()
            .zip(vs)
            .map(|(&old, &new)| {
                let ty = d.b.ty(old);
                d.b.cast_to(new, &ty, d.at)
            })
            .collect();
        d.b.ssa.replace_op(o, &news);
    }

    /// 在模块（`root`）开头补上还没有的 `malloc` / `free` 声明
    fn declare(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, needed: &Needed) {
        let Some(&r) = ssa.regions(root).first() else { return };
        let Some(&top) = ssa.blocks(r).first() else { return };
        let existing: Vec<String> = ssa
            .block_ops(top)
            .filter_map(|o| ssa.get::<llvm::LLVMFuncOp>(o))
            .filter_map(|f| match f.sym_name {
                Attribute::Str { lit, .. } => Some(String::from(&*lit)),
                _ => None,
            })
            .collect();
        let t = self.types;
        let mut b = Build::new(ssa, cx.dialects());
        for &name in needed {
            if existing.iter().any(|e| e == name) {
                continue;
            }
            let ty = match name {
                "malloc" => t.func_type(&[t.index()], &[t.ptr()]),
                _ => t.func_type(&[t.ptr()], &[]),
            };
            b.op(
                &llvm::LLVMFuncOp { sym_name: Attribute::Str { lit: Str::from(name), ty: None }, function_type: Attribute::Type(ty), ..Default::default() },
                At::Start(top),
            );
        }
    }
}

/// 常量 `index` 值（`arith.constant` / `llvm.mlir.constant` 定义的）
fn const_index(ssa: &SsaCfg<'_>, v: ValueId) -> Option<usize> {
    let d = ssa.defining_op(v)?;
    let a = ssa.attrs(d).iter().find(|a| a.name == "value")?.value.as_ref()?;
    match a {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

/// 静态 / 动态混合的列表（静态部分里 `Dim::DYNAMIC` 处依次取动态值）
fn mixed(d: &mut Desc<'_, '_, '_>, statics: &Attribute<'_>, dynamic: &[ValueId]) -> Vec<ValueId> {
    let mut dyn_it = dynamic.iter();
    statics
        .dense_values()
        .unwrap_or_default()
        .into_iter()
        .map(|s| {
            if s == Dim::DYNAMIC {
                let v = *dyn_it.next().expect("动态值个数对得上");
                d.idx(v)
            } else {
                d.int(s)
            }
        })
        .collect()
}
