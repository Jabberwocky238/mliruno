//! `MemRefToLlvm`：memref 方言 → llvm 方言（对应 MLIR 的 `-finalize-memref-to-llvm`）。
//!
//! 有秩 memref 换成描述符 `!llvm.struct<(ptr<N>, ptr<N>, iN, array<R x iN>, array<R x iN>)>`（[`LlvmTypes::descriptor_in`]，
//! `N` 是 memref 的地址空间，0 写成 `ptr`）：分配的指针、对齐的指针、偏移、各维大小、各维步长。类型里静态已知的大小 /
//! 步长 / 偏移直接用常量，其余从描述符取。无秩 memref 换成 `!llvm.struct<(iN, ptr)>`：秩与指向一份有秩描述符的指针。
//!
//! - `alloca` → `llvm.alloca`；`alloc` → `malloc`（给了对齐时多分配对齐字节数再向上对齐；地址空间非 0 时
//!   `addrspacecast`），`dealloc` → `free`；只支持恒等布局。元素字节数用 `getelementptr null[n]` 再 `ptrtoint` 求。
//! - `load` / `store` / `prefetch` / `atomic_rmw`：地址 = `getelementptr 对齐指针[偏移 + Σ 下标 × 步长]`。
//! - `dim`、`rank`、`extract_aligned_pointer_as_index`、`extract_strided_metadata`、`reinterpret_cast`、
//!   `cast`（有秩之间不变；有秩 ↔ 无秩经栈上的描述符）、`memory_space_cast`（指针 `addrspacecast`；无秩时在栈上
//!   另开一份描述符）、`assume_alignment`（`llvm.intr.assume` 带 `align`）；`dim` / `rank` / `dealloc` /
//!   `reinterpret_cast` / `extract_aligned_pointer_as_index` 也收无秩 memref（经指针读有秩描述符的各项）。
//! - `copy`：两边都连续时 `llvm.intr.memcpy`，否则经无秩描述符调运行时 `memrefCopy`。
//! - `global` → `llvm.mlir.global`（嵌套 `!llvm.array`；私有为 `private` 链接），`get_global` →
//!   `llvm.mlir.addressof` + `getelementptr`（分配的指针为 `0xdeadbeef`）。
//! - `view`、`reshape`（形状 memref 静态时直接拼描述符；长度未知时结果为无秩，循环抄大小、算步长）、`transpose`、
//!   `alloca_scope`（stacksave / stackrestore）、`generic_atomic_rmw`（cmpxchg 循环）、`distinct_objects`
//!   （separate_storage 假设）同 MLIR 各自的 lowering。
//!
//! 不转（留下报错，同 MLIR）：`realloc`、`dma_*`、非恒等的仿射布局、地址空间不是整数的 memref，以及需先展开的
//! `subview` / `expand_shape` / `collapse_shape`（`expand-strided-metadata`）。
//!
//! 任务拆分：每个函数一个任务，经 `exec` 并行（[`Split::run_with`]）；各任务交回用到的 `malloc` / `free`，
//! 外层合并后统一往模块里加声明；模块级的 `memref.global` 在外层原地转。

use mlirformat::dialects::llvm::IntegerOverflowFlags;
use crate::consts::CtxBuild;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, Dim, TypeData, OpId, Ty, ValueId, Context, TypeTrait, AttrTrait};
use mlirformat::{Shaped, Scalar, Const, Printer, AffineMap};
use mlirformat::dialects::{llvm, memref};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlircontext::{At, StaticSingleAssignment};

use super::positions;
use super::{Build, LlvmTypes, Split};
use crate::{Behaviors, Pass, PassCx, PassError};

/// memref → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct MemRefToLlvm {
    types: LlvmTypes,
    /// `alloc` 用 `aligned_alloc`（MLIR 选项 `use-aligned-alloc`）
    aligned_alloc: bool,
    /// 运行时函数用 `_mlir_memref_to_llvm_*`（MLIR 选项 `use-generic-functions`）
    generic: bool,
}

impl MemRefToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types, aligned_alloc: false, generic: false }
    }

    /// `alloc` 调 `aligned_alloc(对齐, 字节数)`，不另算对齐的指针（同 MLIR `AlignedAllocOpLowering`）
    pub fn use_aligned_alloc(self, on: bool) -> Self {
        Self { aligned_alloc: on, ..self }
    }

    /// 分配 / 释放调 `_mlir_memref_to_llvm_alloc` / `_mlir_memref_to_llvm_aligned_alloc` / `_mlir_memref_to_llvm_free`
    pub fn use_generic_functions(self, on: bool) -> Self {
        Self { generic: on, ..self }
    }

    /// `alloc` 调的运行时函数
    fn alloc_fn(&self) -> &'static str {
        match (self.generic, self.aligned_alloc) {
            (false, false) => "malloc",
            (false, true) => "aligned_alloc",
            (true, false) => "_mlir_memref_to_llvm_alloc",
            (true, true) => "_mlir_memref_to_llvm_aligned_alloc",
        }
    }

    /// `dealloc` 调的运行时函数
    fn free_fn(&self) -> &'static str {
        if self.generic { "_mlir_memref_to_llvm_free" } else { "free" }
    }
}

/// 用到的运行时函数（`malloc` / `free`）
type Needed = BTreeSet<&'static str>;

impl<E: Executor + Sync> Pass<E> for MemRefToLlvm {
    fn name(&self) -> &str {
        "finalize-memref-to-llvm"
    }

    /// 要往模块里加声明 / 全局，须在模块上跑（同 mlir-opt 的隐式 module）
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let name = Pass::<E>::name(self);
        // `index` 位宽没指定时取数据布局里的（同 MLIR `dataLayoutAnalysis.getAtOrAbove(op)`）
        let this = Self { types: self.types.data_layout(ssa, op), ..*self };
        // 各任务可能在拆出去的函数上跑，看不到模块：模块里已有的 `func.func` 名先在这里取好
        let taken = user_funcs(ssa, op);
        let behaviors = Behaviors::upstream();
        let needed = Split::run_with((exec, cx), name, ssa, op, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = this.work(cx, &behaviors, ssa, root, skip, &taken);
            for k in kids {
                need.extend(k);
            }
            Ok(need)
        })?;
        super::declare_runtime(cx, ssa, op, &this.types, &needed);
        // 同 MLIR applyPartialConversion：转不了的 memref op 原样留下
        Ok(())
    }
}

/// 类型里静态已知的布局：各维大小、步长、偏移（未知为 `None`）与元素类型
pub(super) struct Layout {
    pub(super) sizes: Vec<Option<i64>>,
    pub(super) strides: Vec<Option<i64>>,
    pub(super) offset: Option<i64>,
    pub(super) elem: Ty,
    pub(super) identity: bool,
    /// 地址空间与该空间的指针类型（`ptr<N>`）
    pub(super) space: u32,
    pub(super) ptr: Ty,
}

impl Layout {
    pub(super) fn of(ctx: &Context, t: &LlvmTypes, ty: Ty) -> Option<Self> {
        let s = Shaped::memref(ty, ctx)?;
        let known = |n: i64| (n != Shaped::DYNAMIC).then_some(n);
        let sizes: Vec<Option<i64>> = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect();
        let (strides, offset, identity) = match s.layout(ctx) {
            Some(l) if !AffineMap::of(l, ctx).is_some_and(|m| m.is_identity()) => {
                let sl = s.strided(ctx)?;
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
        // 元素是 memref / vector 时用转换后的类型（同上游类型转换）；tensor 元素不支持
        if Shaped::tensor(s.elem, ctx).is_some() {
            return None;
        }
        let space = t.memref_space(ctx, ty)?;
        Some(Self { sizes, strides, offset, elem: t.convert(ctx, s.elem), identity, space, ptr: t.ptr_in(ctx, space) })
    }
}

impl Layout {
    /// 同 MLIR `MemRefCopyOpLowering` 的连续判断：恒等布局，或静态形状、元素数大于 0 且按行主序连续（大小为 1 的维不看步长）
    fn contiguous(&self) -> bool {
        if self.identity {
            return true;
        }
        let Some(sizes) = self.sizes.iter().copied().collect::<Option<Vec<i64>>>() else { return false };
        if sizes.iter().product::<i64>() <= 0 {
            return false;
        }
        let mut expect = 1i64;
        for i in (0..sizes.len()).rev() {
            if sizes[i] != 1 && self.strides[i] != Some(expect) {
                return false;
            }
            expect *= sizes[i];
        }
        true
    }
}

/// 在 `at` 处读写描述符、做 `iN` 运算的小工具
pub(super) struct Desc<'x, 's, 'a> {
    b: &'x mut Build<'s, 'a>,
    t: LlvmTypes,
    at: At,
}

impl<'x, 's, 'a> Desc<'x, 's, 'a> {
    pub(super) fn new(b: &'x mut Build<'s, 'a>, t: LlvmTypes, at: At) -> Self {
        Self { b, t, at }
    }

    /// 同 MLIR `createIndexAttrConstant`：`llvm.mlir.constant(v : index) : iN`
    pub(super) fn int(&mut self, ctx: &Context, v: i64) -> ValueId {
        let res = self.t.index(ctx);
        self.b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(v as i128, Some(Ty::INDEX))), res: res, ..Default::default() }, self.at)
    }

    pub(super) fn get(&mut self, ctx: &Context, d: ValueId, pos: &[i64], res: Ty) -> ValueId {
        self.b.value(&llvm::ExtractValueOp { container: d, position: positions(ctx, pos), res: res, ..Default::default() }, self.at)
    }

    fn set(&mut self, ctx: &Context, d: ValueId, pos: &[i64], v: ValueId) -> ValueId {
        let res = self.b.ty(d);
        self.b.value(&llvm::InsertValueOp { container: d, value: v, position: positions(ctx, pos), res: res, ..Default::default() }, self.at)
    }

    fn add(&mut self, ctx: &Context, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index(ctx);
        self.b.value(&llvm::AddOp { lhs, rhs, res: res, ..Default::default() }, self.at)
    }

    pub(super) fn mul(&mut self, ctx: &Context, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index(ctx);
        self.b.value(&llvm::MulOp { lhs, rhs, res: res, ..Default::default() }, self.at)
    }

    /// `index` 值转成 `iN`
    pub(super) fn idx(&mut self, ctx: &Context, v: ValueId) -> ValueId {
        let ty = self.t.index(ctx);
        self.b.cast_to(v, ty, self.at)
    }

    /// memref 值的描述符
    fn desc(&mut self, ctx: &Context, m: ValueId) -> Option<(ValueId, Layout)> {
        let ty = self.b.ty(m);
        let lay = Layout::of(ctx, &self.t, ty)?;
        let to = self.t.descriptor_in(ctx, lay.sizes.len(), lay.space);
        Some((self.b.cast_to(m, to, self.at), lay))
    }

    /// 无秩 memref 值的描述符 `{rank, ptr}` 与地址空间；不是无秩 memref 为 `None`
    fn udesc(&mut self, ctx: &Context, m: ValueId) -> Option<(ValueId, u32)> {
        let ty = self.b.ty(m);
        if !self.t.is_unranked_memref(ctx, ty) {
            return None;
        }
        let space = self.t.memref_space(ctx, ty)?;
        let to = self.t.unranked_descriptor(ctx);
        Some((self.b.cast_to(m, to, self.at), space))
    }

    /// 分配 / 对齐指针与偏移（同 MLIR `extractPointersAndOffset`）：有秩从描述符取，无秩经它指向的有秩描述符读
    fn pointers(&mut self, ctx: &Context, m: ValueId) -> Option<(ValueId, ValueId, ValueId)> {
        if let Some((u, space)) = self.udesc(ctx, m) {
            let p = self.get(ctx, u, &[1], self.t.ptr(ctx));
            return Some(self.stored_pointers(ctx, p, space));
        }
        let (d, lay) = self.desc(ctx, m)?;
        let allocated = self.get(ctx, d, &[0], lay.ptr.clone());
        let aligned = self.get(ctx, d, &[1], lay.ptr.clone());
        let offset = self.get(ctx, d, &[2], self.t.index(ctx));
        Some((allocated, aligned, offset))
    }

    /// 只要分配 / 对齐指针（有秩从描述符取，无秩经指针读）
    fn two_pointers(&mut self, ctx: &Context, m: ValueId) -> Option<(ValueId, ValueId)> {
        if let Some((u, space)) = self.udesc(ctx, m) {
            let p = self.get(ctx, u, &[1], self.t.ptr(ctx));
            let ep = self.t.ptr_in(ctx, space);
            let allocated = self.load(p, ep.clone());
            let g = self.gep_const(ctx, p, &[1], ep);
            let aligned = self.load(g, ep);
            return Some((allocated, aligned));
        }
        let (d, lay) = self.desc(ctx, m)?;
        let allocated = self.get(ctx, d, &[0], lay.ptr.clone());
        let aligned = self.get(ctx, d, &[1], lay.ptr.clone());
        Some((allocated, aligned))
    }

    /// 内存里的有秩描述符（地址 `p`，指针在地址空间 `space`）的分配 / 对齐指针与偏移
    /// （同 MLIR `UnrankedMemRefDescriptor::allocatedPtr` / `alignedPtr` / `offset`）
    fn stored_pointers(&mut self, ctx: &Context, p: ValueId, space: u32) -> (ValueId, ValueId, ValueId) {
        let ep = self.t.ptr_in(ctx, space);
        let allocated = self.load(p, ep.clone());
        let g = self.gep_const(ctx, p, &[1], ep);
        let aligned = self.load(g, ep.clone());
        let g = self.gep_const(ctx, p, &[2], ep);
        let offset = self.load(g, self.t.index(ctx));
        (allocated, aligned, offset)
    }

    /// `getelementptr base[常量下标..]`（元素类型 `elem`），结果与 `base` 同类型
    fn gep_const(&mut self, ctx: &Context, base: ValueId, idx: &[i32], elem: Ty) -> ValueId {
        let res = self.b.ty(base);
        self.gep_const_as(ctx, base, idx, elem, res)
    }

    /// 同上，结果类型为 `res`
    fn gep_const_as(&mut self, ctx: &Context, base: ValueId, idx: &[i32], elem: Ty, res: Ty) -> ValueId {
        let h_res = res;
        self.b.value(
            &llvm::GEPOp {
                base,
                raw_constant_indices: ctx.dense_array(32, &idx[..]),
                elem_type: ctx.attr(AttrData::Type(elem.clone())),
                res: h_res,
                ..Default::default()
            },
            self.at,
        )
    }

    fn load(&mut self, addr: ValueId, res: Ty) -> ValueId {
        self.b.value(&llvm::LoadOp { addr, res: res, ..Default::default() }, self.at)
    }

    fn store(&mut self, value: ValueId, addr: ValueId) {
        self.b.op(&llvm::StoreOp { value, addr, ..Default::default() }, self.at);
    }

    fn sub(&mut self, ctx: &Context, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index(ctx);
        self.b.value(&llvm::SubOp { lhs, rhs, res: res, ..Default::default() }, self.at)
    }

    fn addrspacecast(&mut self, arg: ValueId, res: Ty) -> ValueId {
        self.b.value(&llvm::AddrSpaceCastOp { arg, res: res, ..Default::default() }, self.at)
    }

    /// 秩为 `rank` 的有秩描述符在内存里占的字节数（同 MLIR `UnrankedMemRefDescriptor::computeSize`）：
    /// `2 × 指针字节 + (1 + 2 × 秩) × index 字节`
    /// 秩从无秩描述符 `u` 里取
    fn descriptor_bytes(&mut self, ctx: &Context, u: ValueId) -> ValueId {
        let one = self.int(ctx, 1);
        let two = self.int(ctx, 2);
        let index_size = self.int(ctx, self.t.index_bytes());
        let pointer_size = self.int(ctx, self.t.pointer_bytes());
        let double_ptr = self.mul(ctx, two, pointer_size);
        let rank = self.get(ctx, u, &[0], self.t.index(ctx));
        let double_rank = self.mul(ctx, two, rank);
        let inc = self.add(ctx, double_rank, one);
        let rank_bytes = self.mul(ctx, inc, index_size);
        self.add(ctx, double_ptr, rank_bytes)
    }

    /// 无秩描述符 `{rank, p}`
    fn pack_unranked(&mut self, ctx: &Context, rank: ValueId, p: ValueId) -> ValueId {
        let ty = self.t.unranked_descriptor(ctx);
        let h_res = ty;
        let mut u = self.b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, self.at);
        u = self.set(ctx, u, &[0], rank);
        self.set(ctx, u, &[1], p)
    }

    /// `n` 字节的 `i8` 栈空间
    fn alloca_bytes(&mut self, ctx: &Context, n: ValueId) -> ValueId {
        let res = self.t.ptr(ctx);
        self.b.value(&llvm::AllocaOp { array_size: n, elem_type: ctx.attr(AttrData::Type(Ty::I8)), res: res, ..Default::default() }, self.at)
    }

    fn memcpy(&mut self, ctx: &Context, dst: ValueId, src: ValueId, len: ValueId) {
        self.b.op(&llvm::MemcpyOp { dst, src, len, is_volatile: ctx.attr(AttrData::Bool(false)), ..Default::default() }, self.at);
    }

    /// memref 类型的元素类型（转换后）
    fn elem_of(&self, ctx: &Context, ty: Ty) -> Option<Ty> {
        Shaped::memref(ty, ctx).map(|m| self.t.convert(ctx, m.elem))
    }

    fn offset(&mut self, ctx: &Context, d: ValueId, lay: &Layout) -> ValueId {
        match lay.offset {
            Some(o) => self.int(ctx, o),
            None => self.get(ctx, d, &[2], self.t.index(ctx)),
        }
    }

    fn size(&mut self, ctx: &Context, d: ValueId, lay: &Layout, i: usize) -> ValueId {
        match lay.sizes[i] {
            Some(n) => self.int(ctx, n),
            None => self.get(ctx, d, &[3, i as i64], self.t.index(ctx)),
        }
    }

    fn stride(&mut self, ctx: &Context, d: ValueId, lay: &Layout, i: usize) -> ValueId {
        match lay.strides[i] {
            Some(n) => self.int(ctx, n),
            None => self.get(ctx, d, &[4, i as i64], self.t.index(ctx)),
        }
    }

    /// `getelementptr base[idx]`（元素类型 `elem`）
    pub(super) fn gep(&mut self, ctx: &Context, base: ValueId, idx: ValueId, elem: Ty) -> ValueId {
        self.gep_nw(ctx, base, idx, elem, 0)
    }

    /// 同上，带 `noWrapFlags`（位：1 inbounds_flag、2 nusw、4 nuw；`inbounds` = 3）
    fn gep_nw(&mut self, ctx: &Context, base: ValueId, idx: ValueId, elem: Ty, nw: u32) -> ValueId {
        let no_wrap_flags = (nw != 0).then(|| ctx.attr(AttrData::int(nw as i128, Some(Ty::I32))));
        let h_res = self.b.ty(base);
        self.b.value(
            &llvm::GEPOp {
                base,
                dynamic_indices: alloc::vec![idx],
                raw_constant_indices: ctx.dense_array(32, &[-2147483648]),
                elem_type: ctx.attr(AttrData::Type(elem.clone())),
                no_wrap_flags,
                res: h_res,
                ..Default::default()
            },
            self.at,
        )
    }

    /// 元素地址，同 MLIR `getStridedElementPtr`：基址 = 对齐指针（偏移非 0 时再 `gep 偏移`，即 `bufferPtr`），
    /// 有下标时再 `gep Σ 下标 × 步长`（步长为 1 不乘）；没有下标就是基址
    fn address(&mut self, ctx: &Context, d: ValueId, lay: &Layout, indices: &[ValueId]) -> ValueId {
        self.address_nw(ctx, d, lay, indices, 0)
    }

    /// load / store 用：`inbounds`，步长全是静态非负时再加 `nuw`（同 MLIR `getLoadStoreNoWrapFlags`）
    fn address_ls(&mut self, ctx: &Context, d: ValueId, lay: &Layout, indices: &[ValueId]) -> ValueId {
        let nuw = lay.strides.iter().all(|s| matches!(s, Some(n) if *n >= 0));
        self.address_nw(ctx, d, lay, indices, if nuw { 7 } else { 3 })
    }

    /// 同 [`Self::address`]，下标的乘加按 `nw` 带溢出标志（nusw → nsw、nuw → nuw），最后的 gep 带 `nw`
    fn address_nw(&mut self, ctx: &Context, d: ValueId, lay: &Layout, indices: &[ValueId], nw: u32) -> ValueId {
        let flags = (IntegerOverflowFlags::none | (if nw & 2 != 0 { IntegerOverflowFlags::nsw } else { IntegerOverflowFlags::none })) | (if nw & 4 != 0 { IntegerOverflowFlags::nuw } else { IntegerOverflowFlags::none });
        let elem = lay.elem.clone();
        let mut base = self.get(ctx, d, &[1], lay.ptr.clone());
        if lay.offset != Some(0) {
            let off = self.offset(ctx, d, lay);
            base = self.gep(ctx, base, off, elem);
        }
        let mut acc: Option<ValueId> = None;
        for (i, &x) in indices.iter().enumerate() {
            let x = self.idx(ctx, x);
            let term = if lay.strides[i] == Some(1) {
                x
            } else {
                let s = self.stride(ctx, d, lay, i);
                let res = self.t.index(ctx);
                self.b.value(&llvm::MulOp { lhs: x, rhs: s, overflow_flags: flags, res: res, ..Default::default() }, self.at)
            };
            acc = Some(match acc {
                Some(a) => {
                    let res = self.t.index(ctx);
                    self.b.value(&llvm::AddOp { lhs: a, rhs: term, overflow_flags: flags, res: res, ..Default::default() }, self.at)
                }
                None => term,
            });
        }
        match acc {
            Some(idx) => self.gep_nw(ctx, base, idx, elem, nw),
            None => base,
        }
    }

    /// 新描述符：分配 / 对齐指针、偏移、各维大小与步长
    fn build(&mut self, ctx: &Context, rank: usize, space: u32, allocated: ValueId, aligned: ValueId, offset: ValueId, sizes: &[ValueId], strides: &[ValueId]) -> ValueId {
        self.build_with(ctx, rank, space, allocated, aligned, Some(offset), sizes, strides)
    }

    /// 同上，`offset` 为 `None` 时偏移是常量 0，在两个指针之后才建（同 MLIR `createMemRefDescriptor`）
    #[allow(clippy::too_many_arguments)]
    pub(super) fn build_with(&mut self, ctx: &Context, rank: usize, space: u32, allocated: ValueId, aligned: ValueId, offset: Option<ValueId>, sizes: &[ValueId], strides: &[ValueId]) -> ValueId {
        let ty = self.t.descriptor_in(ctx, rank, space);
        let h_res = ty;
        let mut d = self.b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, self.at);
        d = self.set(ctx, d, &[0], allocated);
        d = self.set(ctx, d, &[1], aligned);
        let offset = match offset {
            Some(o) => o,
            None => self.int(ctx, 0),
        };
        d = self.set(ctx, d, &[2], offset);
        for (i, &s) in sizes.iter().enumerate() {
            d = self.set(ctx, d, &[3, i as i64], s);
        }
        for (i, &s) in strides.iter().enumerate() {
            d = self.set(ctx, d, &[4, i as i64], s);
        }
        d
    }

    /// 行主序的各维大小（静态取常量，动态依次取 `dynamic`）与步长，及元素总数（同 MLIR `getMemRefDescriptorSizes`：
    /// 累计步长静态可知时直接建常量，步长为 1 时直接用大小，动态时才乘；溢出用 `poison`）
    pub(super) fn shape(&mut self, ctx: &Context, lay: &Layout, dynamic: &[ValueId]) -> (Vec<ValueId>, Vec<ValueId>, ValueId) {
        let mut dyn_it = dynamic.iter();
        let mut sizes = Vec::with_capacity(lay.sizes.len());
        for s in &lay.sizes {
            let v = match s {
                Some(n) => self.int(ctx, *n),
                None => {
                    let v = *dyn_it.next().expect("动态大小个数对得上");
                    self.idx(ctx, v)
                }
            };
            sizes.push(v);
        }
        let n = sizes.len();
        let mut strides = alloc::vec![None; n];
        let mut stride: Option<i64> = Some(1);
        let mut overflowed = false;
        let mut running = self.int(ctx, 1);
        for i in (0..n).rev() {
            strides[i] = Some(if overflowed { self.poison(ctx) } else { running });
            let use_size = stride == Some(1);
            match lay.sizes[i] {
                None => stride = None,
                Some(sz) => {
                    if let Some(st) = stride {
                        match st.checked_mul(sz) {
                            Some(r) => stride = Some(r),
                            None => overflowed = true,
                        }
                    }
                }
            }
            running = if overflowed {
                self.poison(ctx)
            } else if use_size {
                sizes[i]
            } else {
                match stride {
                    None => self.mul(ctx, running, sizes[i]),
                    Some(st) => self.int(ctx, st),
                }
            };
        }
        (sizes, strides.into_iter().map(|s| s.expect("每维都填了")).collect(), running)
    }

    fn poison(&mut self, ctx: &Context) -> ValueId {
        let res = self.t.index(ctx);
        self.b.value(&llvm::PoisonOp { res: res, ..Default::default() }, self.at)
    }

    /// `getelementptr 对齐指针[偏移]`（偏移从描述符取）
    fn base_plus_offset(&mut self, ctx: &Context, d: ValueId, lay: &Layout) -> ValueId {
        let elem = &lay.elem;
        let p = self.get(ctx, d, &[1], lay.ptr.clone());
        let off = self.get(ctx, d, &[2], self.t.index(ctx));
        self.gep(ctx, p, off, *elem)
    }

    /// 有秩描述符 → 无秩描述符 `{rank, ptr}`（描述符先存到栈上，同 MLIR `promoteOneMemRefDescriptor`）
    fn unranked(&mut self, ctx: &Context, d: ValueId, rank: usize) -> ValueId {
        // 同 MLIR `MemRefCopyOpLowering` 的 makeUnranked：秩常量的属性是 i64
        let res = self.t.index(ctx);
        let h_res = res;
        let r = self.b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(rank as i128, Some(Ty::I64))), res: h_res, ..Default::default() }, self.at);
        let ptr = self.promote_one(ctx, d);
        self.pack_unranked(ctx, r, ptr)
    }

    /// 同 MLIR `promoteOneMemRefDescriptor`：`alloca`（个数为 `i64` 的 1）+ `store`
    fn promote_one(&mut self, ctx: &Context, v: ValueId) -> ValueId {
        let h_res = mlircontext::Ty::I64;
        let one = self.b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(1, Some(Ty::INDEX))), res: h_res, ..Default::default() }, self.at);
        self.promote(ctx, v, one)
    }

    /// 值存到栈上（`alloca` + `store`），返回地址
    fn promote(&mut self, ctx: &Context, v: ValueId, one: ValueId) -> ValueId {
        let ty = self.b.ty(v);
        let h_res = self.t.ptr(ctx);
        let p = self.b.value(&llvm::AllocaOp { array_size: one, elem_type: ctx.attr(AttrData::Type(ty)), res: h_res, ..Default::default() }, self.at);
        self.b.op(&llvm::StoreOp { value: v, addr: p, ..Default::default() }, self.at);
        p
    }

    /// 一个 `elem` 的字节数，同 MLIR `getSizeInBytes`：`ptrtoint(getelementptr null[1])`
    fn elem_bytes(&mut self, ctx: &Context, elem: Ty) -> ValueId {
        let h_res = self.t.ptr(ctx);
        let null = self.b.value(&llvm::ZeroOp { res: h_res, ..Default::default() }, self.at);
        let g = self.gep_const(ctx, null, &[1], elem);
        let res = self.t.index(ctx);
        self.b.value(&llvm::PtrToIntOp { arg: g, res: res, ..Default::default() }, self.at)
    }

    /// `v` 向上对齐到 `a` 的倍数，同 MLIR `createAligned`：bumped = v + (a - 1)，bumped - bumped urem a
    fn round_up(&mut self, ctx: &Context, v: ValueId, a: ValueId) -> ValueId {
        let res = self.t.index(ctx);
        let one = self.int(ctx, 1);
        let h_res = res;
        let bump = self.b.value(&llvm::SubOp { lhs: a, rhs: one, res: h_res, ..Default::default() }, self.at);
        let bumped = self.add(ctx, v, bump);
        let h_res = res;
        let m = self.b.value(&llvm::URemOp { lhs: bumped, rhs: a, res: h_res, ..Default::default() }, self.at);
        self.b.value(&llvm::SubOp { lhs: bumped, rhs: m, res: res, ..Default::default() }, self.at)
    }

    /// `n` 个 `elem` 的字节数：`ptrtoint(getelementptr null[n])`
    pub(super) fn bytes(&mut self, ctx: &Context, n: ValueId, elem: Ty) -> ValueId {
        let ptr = self.t.ptr(ctx);
        let h_res = ptr;
        let null = self.b.value(&llvm::ZeroOp { res: h_res, ..Default::default() }, self.at);
        let g = self.gep(ctx, null, n, elem);
        let res = self.t.index(ctx);
        self.b.value(&llvm::PtrToIntOp { arg: g, res: res, ..Default::default() }, self.at)
    }
}

impl MemRefToLlvm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 memref op，交回用到的运行时函数
    fn work(&self, cx: PassCx<'_>, behaviors: &Behaviors, ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId], taken: &[String]) -> Needed {
        let ctx = cx.ctx();
        let mut need = Needed::new();
        let before = super::casts_before(ssa, root, skip);
        // 同 MLIR 转换驱动：不合法（llvm 方言、func.func 之外）的 op 都先试折叠（见 `fold_first`）；折出的常量
        // （`arith.constant`）这个 pass 转不了，那样的折叠不做，原地折叠（如交换律把常量挪到右边）照做
        for o in Split::ops_within(ssa, root, skip) {
            if ssa.op(o).exists() && !super::llvm_legal(ssa.op(o).name()) && !ssa.op(o).is::<mlirformat::dialects::func::FuncOp>() {
                super::fold_first(cx, behaviors, ssa, o, &|_: &str| false);
            }
        }
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).name().starts_with("memref.")).collect();
        let mut b = Build::new(ssa, cx.dialects()).keep_old_casts(&before);
        for o in ops {
            if !b.ssa.op(o).exists() {
                continue;
            }
            let mut d = Desc { b: &mut b, t: self.types, at: At::Before(o) };
            let done = self.one(ctx, &mut d, o, taken, &mut need);
            if done == Some(true) {
                b.ssa.op_mut(o).erase();
            }
        }
        super::drop_dead_casts(ssa, root, skip, &before);
        need
    }

    /// 转一个 op：`Some(true)` 已换好、原 op 待删；`Some(false)` 已自己替换掉；`None` 不转
    /// `taken`：模块里已有的 `func.func` 名（见 [`user_funcs`]）
    fn one(&self, ctx: &Context, d: &mut Desc<'_, '_, '_>, o: OpId, taken: &[String], need: &mut Needed) -> Option<bool> {
        let t = self.types;
        // 同 MLIR 适配器：先按操作数顺序把要换类型的操作数都转好（转换用不上的，最后当死转换删掉）
        if d.b.ssa.op(o).name().starts_with("memref.") {
            for v in d.b.ssa.op(o).operands().to_vec() {
                let ty = d.b.ty(v);
                let c = t.convert(ctx, ty);
                if c != ty {
                    d.b.cast_to(v, c, d.at);
                }
            }
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::LoadOp>() {
            let (m, lay) = d.desc(ctx, x.memref)?;
            let (alignment, nontemporal, invariant) = (x.alignment.clone(), is_true(ctx, &x.nontemporal), is_true(ctx, &x.invariant));
            let p = d.address_ls(ctx, m, &lay, &x.indices);
            let res = lay.elem.clone();
            let v = d.b.value(&llvm::LoadOp { addr: p, res: res, alignment, nontemporal, invariant, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::StoreOp>() {
            let (m, lay) = d.desc(ctx, x.memref)?;
            let (alignment, nontemporal, v) = (x.alignment.clone(), is_true(ctx, &x.nontemporal), x.value);
            let p = d.address_ls(ctx, m, &lay, &x.indices);
            let elem = lay.elem.clone();
            let value = d.b.cast_to(v, elem, d.at);
            d.b.op(&llvm::StoreOp { value, addr: p, alignment, nontemporal, ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::AllocaOp>() {
            let lay = Layout::of(ctx, &t, x.memref)?;
            if !lay.identity {
                return None;
            }
            let (sizes, strides, total) = d.shape(ctx, &lay, &x.dynamic_sizes);
            let res = lay.ptr.clone();
            let p = d.b.value(&llvm::AllocaOp { array_size: total, alignment: x.alignment.clone(), elem_type: ctx.attr(AttrData::Type(lay.elem.clone())), res: res, ..Default::default() }, d.at);
            let v = d.build_with(ctx, lay.sizes.len(), lay.space, p, p, None, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::AllocOp>() {
            let callee = self.alloc_fn();
            if taken.iter().any(|n| n == callee) {
                return None;
            }
            let lay = Layout::of(ctx, &t, x.memref)?;
            if !lay.identity {
                return None;
            }
            let attr_align = x.alignment.as_ref().and_then(|a| match ctx.attr_data(*a) {
                a @ AttrData::Int { .. } => a.as_i64(),
                _ => None,
            });
            if self.aligned_alloc {
                // 同 MLIR `AlignedAllocOpLowering`：对齐取属性，否则元素字节数向上取 2 的幂（至少 16）；
                // 总字节数不是对齐的倍数时向上补齐
                let Some(s) = Shaped::of(x.memref, ctx) else { return None };
                let eb = type_bytes(ctx, &t, s.elem)?;
                let align = attr_align.unwrap_or_else(|| 16.max(eb.next_power_of_two() as i64));
                let static_bytes = lay.sizes.iter().flatten().fold(eb, |a, &n| a.wrapping_mul(n as u64));
                let (sizes, strides, total) = d.shape(ctx, &lay, &x.dynamic_sizes);
                let mut bytes = d.bytes(ctx, total, lay.elem);
                let a = d.int(ctx, align);
                if align <= 0 || static_bytes % align as u64 != 0 {
                    bytes = d.round_up(ctx, bytes, a);
                }
                let ptr = t.ptr(ctx);
                let h_res = ptr;
                let call = d.b.op(
                    &llvm::CallOp {
                        callee_operands: alloc::vec![a, bytes],
                        callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&callee)]).into()))),
                        op_bundle_sizes: ctx.dense_array::<usize>(32, &[]),
                        result: alloc::vec![h_res],
                        ..Default::default()
                    },
                    d.at,
                );
                need.insert(callee);
                let mut p = d.b.ssa.op(call).results()[0];
                if lay.space != 0 {
                    p = d.addrspacecast(p, lay.ptr.clone());
                }
                let v = d.build_with(ctx, lay.sizes.len(), lay.space, p, p, None, &sizes, &strides);
                self.finish(d, o, v);
                return Some(false);
            }
            let (sizes, strides, total) = d.shape(ctx, &lay, &x.dynamic_sizes);
            let mut bytes = d.bytes(ctx, total, lay.elem);
            // 同 MLIR `AllocOpLowering::getAlignment`：有 alignment 属性用它；元素不是标量（如 memref）时用元素的字节数
            let scalar = Shaped::of(x.memref, ctx).is_some_and(|s| matches!(ctx.ty_data(s.elem), TypeData::Integer { .. } | &TypeData::Index | TypeData::Float(_)));
            let align = match attr_align {
                Some(a) => Some(d.int(ctx, a)),
                None if !scalar => Some(d.elem_bytes(ctx, lay.elem)),
                None => None,
            };
            if let Some(a) = align {
                bytes = d.add(ctx, bytes, a);
            }
            let ptr = t.ptr(ctx);
            let h_res = ptr;
            let call = d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![bytes],
                    callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&callee)]).into()))),
                    op_bundle_sizes: ctx.dense_array::<usize>(32, &[]),
                    result: alloc::vec![h_res],
                    ..Default::default()
                },
                d.at,
            );
            need.insert(callee);
            let mut allocated = d.b.ssa.op(call).results()[0];
            // 同 MLIR `castAllocFuncResult`：地址空间不是 0 时 `addrspacecast`
            if lay.space != 0 {
                allocated = d.addrspacecast(allocated, lay.ptr.clone());
            }
            let ptr = lay.ptr.clone();
            let aligned = match align {
                Some(a) => {
                    // 同 MLIR `createAligned`：bumped = p + (a - 1)，bumped - bumped urem a
                    let res = t.index(ctx);
                    let pi = d.b.value(&llvm::PtrToIntOp { arg: allocated, res: res, ..Default::default() }, d.at);
                    let aligned = d.round_up(ctx, pi, a);
                    d.b.value(&llvm::IntToPtrOp { arg: aligned, res: ptr, ..Default::default() }, d.at)
                }
                None => allocated,
            };
            let v = d.build_with(ctx, lay.sizes.len(), lay.space, allocated, aligned, None, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::DeallocOp>() {
            let callee = self.free_fn();
            if taken.iter().any(|n| n == callee) {
                return None;
            }
            let p = match d.udesc(ctx, x.memref) {
                // 同 MLIR：无秩经它指向的有秩描述符读分配的指针
                Some((u, space)) => {
                    let q = d.get(ctx, u, &[1], t.ptr(ctx));
                    d.load(q, t.ptr_in(ctx, space))
                }
                None => {
                    let (m, lay) = d.desc(ctx, x.memref)?;
                    d.get(ctx, m, &[0], lay.ptr.clone())
                }
            };
            d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![p],
                    callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&callee)]).into()))),
                    op_bundle_sizes: ctx.dense_array::<usize>(32, &[]),
                    ..Default::default()
                },
                d.at,
            );
            need.insert(callee);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::DimOp>() {
            // 同 MLIR `extractSizeOfUnrankedMemRef`：把指向的描述符当 `memref<T>` 的描述符取偏移字段地址，再往后数 `下标 + 1` 个 index
            if let Some((u, space)) = d.udesc(ctx, x.source) {
                let p = d.get(ctx, u, &[1], t.ptr(ctx));
                let scalar = t.descriptor(ctx, 0);
                let offset_ptr = d.gep_const_as(ctx, p, &[0, 2], scalar, t.ptr_in(ctx, space));
                let one = d.int(ctx, 1);
                let idx = d.idx(ctx, x.index);
                let k = d.add(ctx, one, idx);
                let size_ptr = d.gep(ctx, offset_ptr, k, t.index(ctx));
                let v = d.load(size_ptr, t.index(ctx));
                self.finish(d, o, v);
                return Some(false);
            }
            let (m, lay) = d.desc(ctx, x.source)?;
            let rank = lay.sizes.len();
            let v = match const_index(d.b.ssa, x.index) {
                Some(i) if i < rank => d.size(ctx, m, &lay, i),
                // 同 MLIR `MemRefDescriptor::size(pos)`：各维大小存到栈上再按下标取
                _ => {
                    let arr = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.array<{rank} x {}>", Printer::type_text(ctx, t.index(ctx))));
                    let one = d.int(ctx, 1);
                    let sizes = d.get(ctx, m, &[3], arr.clone());
                    let p = d.b.value(&llvm::AllocaOp { array_size: one, elem_type: ctx.attr(AttrData::Type(arr.clone())), res: t.ptr(ctx), ..Default::default() }, d.at);
                    d.b.op(&llvm::StoreOp { value: sizes, addr: p, ..Default::default() }, d.at);
                    let idx = d.idx(ctx, x.index);
                    let h_res = t.ptr(ctx);
                    let g = d.b.value(
                        &llvm::GEPOp {
                            base: p,
                            dynamic_indices: alloc::vec![idx],
                            raw_constant_indices: ctx.dense_array(32, &[0, -2147483648]),
                            elem_type: ctx.attr(AttrData::Type(arr)),
                            res: h_res,
                            ..Default::default()
                        },
                        d.at,
                    );
                    d.b.value(&llvm::LoadOp { addr: g, res: t.index(ctx), ..Default::default() }, d.at)
                }
            };
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::RankOp>() {
            if let Some((u, _)) = d.udesc(ctx, x.memref) {
                let v = d.get(ctx, u, &[0], t.index(ctx));
                self.finish(d, o, v);
                return Some(false);
            }
            let lay = Layout::of(ctx, &t, d.b.ty(x.memref))?;
            let v = d.int(ctx, lay.sizes.len() as i64);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::ExtractAlignedPointerAsIndexOp>() {
            let p = match d.udesc(ctx, x.source) {
                Some((u, space)) => {
                    let q = d.get(ctx, u, &[1], t.ptr(ctx));
                    let ep = t.ptr_in(ctx, space);
                    let g = d.gep_const(ctx, q, &[1], ep);
                    d.load(g, ep)
                }
                None => {
                    let (m, lay) = d.desc(ctx, x.source)?;
                    d.get(ctx, m, &[1], lay.ptr.clone())
                }
            };
            let res = t.index(ctx);
            let v = d.b.value(&llvm::PtrToIntOp { arg: p, res: res, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::ExtractStridedMetadataOp>() {
            let (m, lay) = d.desc(ctx, x.source)?;
            let allocated = d.get(ctx, m, &[0], lay.ptr.clone());
            let aligned = d.get(ctx, m, &[1], lay.ptr.clone());
            let base = d.build_with(ctx, 0, lay.space, allocated, aligned, None, &[], &[]);
            let mut vs = alloc::vec![base, d.offset(ctx, m, &lay)];
            for i in 0..lay.sizes.len() {
                vs.push(d.size(ctx, m, &lay, i));
            }
            for i in 0..lay.sizes.len() {
                vs.push(d.stride(ctx, m, &lay, i));
            }
            self.finish_all(d, o, &vs);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::ReinterpretCastOp>() {
            // 同 MLIR `convertSourceMemRefToDescriptor` 的建 op 顺序：动态值（适配器里已转好）→ poison → 两个指针 →
            // 偏移 → 各维交替大小、步长，常量在用到时才建
            let out = Layout::of(ctx, &t, x.result)?;
            let offsets = Lazy::new(ctx, d, x.static_offsets, &x.offsets);
            let sizes = Lazy::new(ctx, d, x.static_sizes, &x.sizes);
            let strides = Lazy::new(ctx, d, x.static_strides, &x.strides);
            let ty = t.descriptor_in(ctx, out.sizes.len(), out.space);
            let mut v = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
            let (allocated, aligned) = d.two_pointers(ctx, x.source)?;
            v = d.set(ctx, v, &[0], allocated);
            v = d.set(ctx, v, &[1], aligned);
            let off = offsets.get(ctx, d, 0)?;
            v = d.set(ctx, v, &[2], off);
            for i in 0..out.sizes.len() {
                let s = sizes.get(ctx, d, i)?;
                v = d.set(ctx, v, &[3, i as i64], s);
                let s = strides.get(ctx, d, i)?;
                v = d.set(ctx, v, &[4, i as i64], s);
            }
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `MemRefCastOpLowering`：有秩之间描述符不变；有秩 → 无秩把描述符存到栈上；无秩 → 有秩从指针读出描述符
        if let Some(x) = d.b.ssa.op(o).get::<memref::CastOp>() {
            let src = d.b.ty(x.source);
            let (su, du) = (t.is_unranked_memref(ctx, src), t.is_unranked_memref(ctx, x.dest));
            let v = match (su, du) {
                (false, false) => {
                    if t.convert(ctx, src) != t.convert(ctx, x.dest) {
                        return None;
                    }
                    d.desc(ctx, x.source)?.0
                }
                (false, true) => {
                    let (m, lay) = d.desc(ctx, x.source)?;
                    let p = d.promote_one(ctx, m);
                    let r = d.int(ctx, lay.sizes.len() as i64);
                    d.pack_unranked(ctx, r, p)
                }
                (true, false) => {
                    let (u, _) = d.udesc(ctx, x.source)?;
                    let p = d.get(ctx, u, &[1], t.ptr(ctx));
                    let ty = t.memref_descriptor(ctx, x.dest)?;
                    d.load(p, ty)
                }
                (true, true) => return None,
            };
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::MemorySpaceCastOp>() {
            return self.memory_space_cast(ctx, d, o, &x);
        }
        // 同 MLIR：`llvm.intr.assume(true) ["align"(基址, 对齐)]`，结果就是原 memref
        if let Some(x) = d.b.ssa.op(o).get::<memref::AssumeAlignmentOp>() {
            let (m, lay) = d.desc(ctx, x.memref)?;
            let ptr = d.address(ctx, m, &lay, &[]);
            let cond = d.b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(true)), res: Ty::I1, ..Default::default() }, d.at);
            let align: i64 = match ctx.attr_data(x.alignment) {
                a @ AttrData::Int { .. } => a.as_i64()?,
                _ => return None,
            };
            let align = d.int(ctx, align);
            d.b.op(
                &llvm::AssumeOp {
                    cond,
                    op_bundle_operands: alloc::vec![ptr, align],
                    op_bundle_sizes: ctx.dense_array(32, &[2]),
                    op_bundle_tags: Some(ctx.attr(AttrData::Array((alloc::vec![ctx.str_attr("align")]).into()))),
                    ..Default::default()
                },
                d.at,
            );
            d.b.ssa.op_mut(o).replace(&[x.memref]);
            return Some(false);
        }
        // 同 MLIR `MemRefCopyOpLowering`：两边都连续时 `llvm.intr.memcpy`，否则经无秩描述符调运行时 `memrefCopy`
        if let Some(x) = d.b.ssa.op(o).get::<memref::CopyOp>() {
            let src_ty = d.b.ty(x.source);
            let dst_ty = d.b.ty(x.target);
            let sl = Layout::of(ctx, &t, src_ty);
            let tl = Layout::of(ctx, &t, dst_ty);
            if let (Some(sl), Some(tl)) = (&sl, &tl)
                && sl.contiguous()
                && tl.contiguous()
            {
                let (s, _) = d.desc(ctx, x.source)?;
                let (g, _) = d.desc(ctx, x.target)?;
                let mut total = d.int(ctx, 1);
                for i in 0..sl.sizes.len() {
                    let n = d.get(ctx, s, &[3, i as i64], t.index(ctx));
                    total = d.mul(ctx, total, n);
                }
                let elem_size = d.elem_bytes(ctx, sl.elem);
                let bytes = d.mul(ctx, total, elem_size);
                let src = d.base_plus_offset(ctx, s, sl);
                let dst = d.base_plus_offset(ctx, g, tl);
                d.memcpy(ctx, dst, src, bytes);
                return Some(true);
            }
            let elem = d.elem_of(ctx, src_ty)?;
            let save = d.b.value(&llvm::StackSaveOp { res: t.ptr(ctx), ..Default::default() }, d.at);
            // 有秩的先包成无秩描述符，无秩的直接用
            let as_unranked = |d: &mut Desc<'_, '_, '_>, v: ValueId, lay: &Option<Layout>| -> Option<ValueId> {
                match lay {
                    Some(l) => {
                        let (m, _) = d.desc(ctx, v)?;
                        Some(d.unranked(ctx, m, l.sizes.len()))
                    }
                    None => Some(d.udesc(ctx, v)?.0),
                }
            };
            let src = as_unranked(d, x.source, &sl)?;
            let dst = as_unranked(d, x.target, &tl)?;
            let one = d.int(ctx, 1);
            let src = d.promote(ctx, src, one);
            let dst = d.promote(ctx, dst, one);
            let elem_size = d.elem_bytes(ctx, elem);
            d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![elem_size, src, dst],
                    callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym("memrefCopy")]).into()))),
                    op_bundle_sizes: ctx.dense_array::<usize>(32, &[]),
                    ..Default::default()
                },
                d.at,
            );
            need.insert("memrefCopy");
            d.b.op(&llvm::StackRestoreOp { ptr: save, ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::PrefetchOp>() {
            let (m, lay) = d.desc(ctx, x.memref)?;
            let addr = d.address(ctx, m, &lay, &x.indices);
            // 整数照抄，true / false 为 1 / 0，别的为 0
            let flag = |a: Attr| -> Attr { ctx.attr(AttrData::int(i128::from(ctx.attr_data(a).as_i64().or_else(|| ctx.attr_data(a).as_bool().map(i64::from)).unwrap_or(0)), Some(Ty::I32))) };
            d.b.op(&llvm::Prefetch { addr, rw: flag(x.is_write), hint: flag(x.locality_hint), cache: flag(x.is_data_cache), ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::GenericAtomicRMWOp>() {
            return self.generic_atomic_rmw(ctx, d, o, &x);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::AllocaScopeOp>() {
            return Some(alloca_scope(ctx, d, o, &x));
        }
        // 同 MLIR：两两 `llvm.intr.assume(true) ["separate_storage"(p, q)]`，结果就是操作数
        if let Some(x) = d.b.ssa.op(o).get::<memref::DistinctObjectsOp>() {
            if x.operands.len() > 1 {
                let mut ptrs = Vec::with_capacity(x.operands.len());
                for &v in &x.operands {
                    let (m, lay) = d.desc(ctx, v)?;
                    ptrs.push(d.address(ctx, m, &lay, &[]));
                }
                let cond = d.b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(true)), res: Ty::I1, ..Default::default() }, d.at);
                for i in 0..ptrs.len() - 1 {
                    for j in i + 1..ptrs.len() {
                        d.b.op(
                            &llvm::AssumeOp {
                                cond,
                                op_bundle_operands: alloc::vec![ptrs[i], ptrs[j]],
                                op_bundle_sizes: ctx.dense_array(32, &[2]),
                                op_bundle_tags: Some(ctx.attr(AttrData::Array((alloc::vec![ctx.str_attr("separate_storage")]).into()))),
                                ..Default::default()
                            },
                            d.at,
                        );
                    }
                }
            }
            d.b.ssa.op_mut(o).replace(&x.operands);
            return Some(false);
        }
        // 同 MLIR `TransposeOpLowering`：大小、步长按置换重排
        if let Some(x) = d.b.ssa.op(o).get::<memref::TransposeOp>() {
            let (m, lay) = d.desc(ctx, x.in_)?;
            let map = mlirformat::AffineMap::of(x.permutation, ctx)?;
            let perm: Vec<usize> = map.results.iter().map(|e| if let mlirformat::AffineExpr::Dim(p) = e { Some(*p as usize) } else { None }).collect::<Option<_>>()?;
            if perm.iter().enumerate().all(|(i, &p)| i == p) {
                self.finish(d, o, m);
                return Some(false);
            }
            // 建 op 顺序同上游：poison，再逐个取出、放入（各维交替大小、步长）
            let ty = t.descriptor_in(ctx, lay.sizes.len(), lay.space);
            let mut v = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
            let allocated = d.get(ctx, m, &[0], lay.ptr.clone());
            v = d.set(ctx, v, &[0], allocated);
            let aligned = d.get(ctx, m, &[1], lay.ptr.clone());
            v = d.set(ctx, v, &[1], aligned);
            let offset = d.get(ctx, m, &[2], t.index(ctx));
            v = d.set(ctx, v, &[2], offset);
            for (i, &p) in perm.iter().enumerate() {
                let size = d.get(ctx, m, &[3, p as i64], t.index(ctx));
                v = d.set(ctx, v, &[3, i as i64], size);
                let stride = d.get(ctx, m, &[4, p as i64], t.index(ctx));
                v = d.set(ctx, v, &[4, i as i64], stride);
            }
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `ViewOpLowering`：对齐指针按字节偏移前移，偏移 0，大小静态取常量、动态依次取，步长按行主序
        if let Some(x) = d.b.ssa.op(o).get::<memref::ViewOp>() {
            let (m, src) = d.desc(ctx, x.source)?;
            let out = Layout::of(ctx, &t, x.result)?;
            if out.offset != Some(0) || out.strides.last().is_some_and(|s| *s != Some(1) && *s != Some(0)) {
                return None;
            }
            // 建 op 顺序同上游：适配器里的值（已转好）→ poison → 逐项取出、放入；各维从内到外先大小后步长
            let shift = d.idx(ctx, x.byte_shift);
            let dynamic: Vec<ValueId> = x.sizes.iter().map(|&v| d.idx(ctx, v)).collect();
            let rank = out.sizes.len();
            let ty = t.descriptor_in(ctx, rank, out.space);
            let mut v = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
            let allocated = d.get(ctx, m, &[0], src.ptr.clone());
            v = d.set(ctx, v, &[0], allocated);
            let aligned = d.get(ctx, m, &[1], src.ptr.clone());
            let aligned = d.gep(ctx, aligned, shift, src.elem);
            v = d.set(ctx, v, &[1], aligned);
            let zero = d.int(ctx, 0);
            v = d.set(ctx, v, &[2], zero);
            let mut stride: Option<ValueId> = None;
            let mut next: Option<ValueId> = None;
            let mut dyn_idx = out.sizes.iter().filter(|s| s.is_none()).count();
            for i in (0..rank).rev() {
                let size = match out.sizes[i] {
                    Some(n) => d.int(ctx, n),
                    None => {
                        dyn_idx -= 1;
                        dynamic[dyn_idx]
                    }
                };
                v = d.set(ctx, v, &[3, i as i64], size);
                let st = match (out.strides[i], next) {
                    (Some(n), _) => d.int(ctx, n),
                    (None, Some(nx)) => match stride {
                        Some(r) => d.mul(ctx, r, nx),
                        None => nx,
                    },
                    (None, None) => d.int(ctx, 1),
                };
                v = d.set(ctx, v, &[4, i as i64], st);
                stride = Some(st);
                next = Some(size);
            }
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `MemRefReshapeOpLowering`（形状 memref 静态时）：指针照搬，偏移取常量，大小静态取常量、动态从形状
        // memref 读，步长从内到外累乘
        if let Some(x) = d.b.ssa.op(o).get::<memref::ReshapeOp>() {
            let (sh, shl) = d.desc(ctx, x.shape)?;
            if shl.sizes.iter().any(Option::is_none) {
                return self.reshape_unranked(ctx, d, o, &x, sh, &shl);
            }
            // 建 op 顺序同上游 `convertSourceMemRefToDescriptor`：poison → 两个指针 → 偏移 → 各维从内到外大小、步长
            // （动态大小由 `memref.load` 从形状 memref 读，即按 load 的降级：gep 带 `inbounds|nuw`）
            let out = Layout::of(ctx, &t, x.result)?;
            let ty = t.descriptor_in(ctx, out.sizes.len(), out.space);
            let mut v = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
            let (allocated, aligned) = d.two_pointers(ctx, x.source)?;
            v = d.set(ctx, v, &[0], allocated);
            v = d.set(ctx, v, &[1], aligned);
            let offset = d.int(ctx, out.offset?);
            v = d.set(ctx, v, &[2], offset);
            let rank = out.sizes.len();
            let mut stride: Option<ValueId> = None;
            for i in (0..rank).rev() {
                let st = match (out.strides[i], stride) {
                    (Some(n), _) => d.int(ctx, n),
                    (None, Some(s)) => s,
                    (None, None) => d.int(ctx, 1),
                };
                let size = match out.sizes[i] {
                    Some(n) => d.int(ctx, n),
                    None => {
                        let k = d.int(ctx, i as i64);
                        let p = d.address_ls(ctx, sh, &shl, &[k]);
                        let elem = shl.elem.clone();
                        let v = d.b.value(&llvm::LoadOp { addr: p, res: elem, ..Default::default() }, d.at);
                        // 同上游：形状 memref 的元素是 index 时，load 出的 index 再 materialize 回 iN，留下一对转换
                        // （由 reconcile 消掉）
                        if !Shaped::of(d.b.ty(x.shape), ctx).is_some_and(|s| matches!(s.elem, Ty::INDEX)) {
                            v
                        } else {
                            let ix = d.b.value(&UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![Ty::INDEX], ..Default::default() }, d.at);
                            d.b.value(&UnrealizedConversionCast { inputs: alloc::vec![ix], outputs: alloc::vec![t.index(ctx)], ..Default::default() }, d.at)
                        }
                    }
                };
                v = d.set(ctx, v, &[3, i as i64], size);
                v = d.set(ctx, v, &[4, i as i64], st);
                stride = Some(d.mul(ctx, st, size));
            }
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::AtomicRMWOp>() {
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
                K::maximumf => L::Fmaximum,
                K::maxnumf => L::Fmax,
                K::minimumf => L::Fminimum,
                K::minnumf => L::Fmin,
                _ => return None,
            };
            let (m, lay) = d.desc(ctx, x.memref)?;
            let ptr = d.address(ctx, m, &lay, &x.indices);
            let elem = lay.elem.clone();
            let val = d.b.cast_to(x.value, elem, d.at);
            let v = d.b.value(&llvm::AtomicRMWOp { ptr, val, bin_op, ordering: llvm::AtomicOrdering::AcqRel, res: elem, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `GetGlobalMemrefOpLowering`：对齐指针 = `getelementptr @g[0, 0, ..]`（秩 + 1 个 0），分配的指针是
        // 不会被释放的标记值 `0xdeadbeef`
        if let Some(x) = d.b.ssa.op(o).get::<memref::GetGlobalOp>() {
            let lay = Layout::of(ctx, &t, x.result)?;
            // 同上游（AllocLike，sizeInBytes）：总字节数照样算出来，虽然用不上
            let (sizes, strides, total) = d.shape(ctx, &lay, &[]);
            d.bytes(ctx, total, lay.elem);
            let array = global_type(ctx, &lay)?;
            let p = d.b.value(&llvm::AddressOfOp { global_name: x.name.clone(), res: lay.ptr, ..Default::default() }, d.at);
            let zeros: Vec<i32> = alloc::vec![0; lay.sizes.len() + 1];
            let aligned = d.gep_const(ctx, p, &zeros, array);
            let int_ptr = ctx.int(t.pointer_bytes() as u32 * 8);
            let beef = d.b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(3735928559, Some(Ty::INDEX))), res: int_ptr, ..Default::default() }, d.at);
            let allocated = d.b.value(&llvm::IntToPtrOp { arg: beef, res: lay.ptr, ..Default::default() }, d.at);
            let v = d.build_with(ctx, lay.sizes.len(), lay.space, allocated, aligned, None, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.op(o).get::<memref::GlobalOp>() {
            let lay = Layout::of(ctx, &t, x.type_)?;
            let global_type = global_type(ctx, &lay)?;
            let uninitialized = matches!(x.initial_value.map(|x| ctx.attr_data(x)), Some(AttrData::Unit));
            let linkage = if x.sym_visibility.as_deref() == Some("private") { mlirformat::Linkage::Private } else { mlirformat::Linkage::External };
            let value = match x.initial_value.map(|x| ctx.attr_data(x)) {
                None | Some(AttrData::Unit) => None,
                // 0 维：全局是元素类型，取出唯一（splat）的值（同上游 `getSplatValue`）
                Some(AttrData::Builtin { name, body, .. }) if lay.sizes.is_empty() && ctx.sym_str(*name) == "dense" => {
                    let lit = ctx.sym_str(*body).trim().trim_start_matches('<').trim_end_matches('>').trim();
                    // 按元素类型读出再写回（i1 为 true / false）
                    Some(Scalar::parse(ctx, lit, lay.elem)?.into_attr(ctx, lay.elem.clone()))
                }
                Some(AttrData::Builtin { name, body, ty }) => Some(ctx.attr(AttrData::Builtin {
                    name: name.clone(),
                    body: body.clone(),
                    ty: ty.as_ref().map(|ty| match ty {
                        _ if let Some(s) = Shaped::of(*ty, ctx) => Shaped::with_elem(*ty, t.convert(ctx, s.elem), ctx),
                        _ => t.convert(ctx, *ty),
                    }),
                })),
                Some(a) => Some(ctx.attr(a.clone())),
            };
            let g = d.b.op(
                &llvm::GlobalOp {
                    global_type: global_type.clone(),
                    constant: x.constant,
                    sym_name: x.sym_name.clone(),
                    linkage,
                    value,
                    alignment: x.alignment.clone(),
                    addr_space: (lay.space != 0).then(|| ctx.attr(AttrData::int((lay.space) as i128, Some(Ty::I32)))),
                    ..Default::default()
                },
                d.at,
            );
            // 未初始化的（非外部）全局：初始化区里返回 `undef`
            if uninitialized {
                let r = d.b.ssa.op(g).regions()[0];
                let blk = d.b.ssa.region_mut(r).add_block();
                let u = d.b.value(&llvm::UndefOp { res: global_type, ..Default::default() }, At::End(blk));
                d.b.op(&llvm::ReturnOp { arg: alloc::vec![u], ..Default::default() }, At::End(blk));
            }
            return Some(true);
        }
        None
    }

    /// 用描述符 / 值 `v` 替换 `o` 的单个结果（类型不同的转回原类型）
    fn finish(&self, d: &mut Desc<'_, '_, '_>, o: OpId, v: ValueId) {
        self.finish_all(d, o, &[v]);
    }

    fn finish_all(&self, d: &mut Desc<'_, '_, '_>, o: OpId, vs: &[ValueId]) {
        let olds = d.b.ssa.op(o).results().to_vec();
        let news: Vec<ValueId> = olds
            .iter()
            .zip(vs)
            .map(|(&old, &new)| {
                let ty = d.b.ty(old);
                d.b.cast_to(new, ty, d.at)
            })
            .collect();
        d.b.ssa.op_mut(o).replace(&news);
    }
}

/// 常量 `index` 值（`arith.constant` / `llvm.mlir.constant` 定义的）
fn const_index(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<usize> {
    let ctx = ssa.ctx();
    let d = ssa.value(v).defining_op()?;
    let a = match (ssa.op(d).get::<mlirformat::dialects::arith::Constant>(), ssa.op(d).get::<llvm::ConstantOp>()) {
        (Some(c), _) => c.value.clone(),
        (_, Some(c)) => c.value.clone(),
        _ => return None,
    };
    match ctx.attr_data(a) {
        a @ AttrData::Int { .. } => a.as_i64().and_then(|v| usize::try_from(v).ok()),
        _ => None,
    }
}

/// 静态 / 动态混写的一列值（`static_sizes` + `sizes` 等）：动态值先转好，静态值用到时才建常量
struct Lazy {
    statics: Vec<i64>,
    dynamic: Vec<Option<ValueId>>,
}

impl Lazy {
    fn new(ctx: &Context, d: &mut Desc<'_, '_, '_>, statics: Attr, dynamic: &[ValueId]) -> Self {
        let statics = Const::ints_of(ctx, statics).unwrap_or_default();
        let mut dyn_it = dynamic.iter();
        let dynamic = statics.iter().map(|&s| if s == Shaped::DYNAMIC { dyn_it.next().map(|&v| d.idx(ctx, v)) } else { None }).collect();
        Lazy { statics, dynamic }
    }

    fn get(&self, ctx: &Context, d: &mut Desc<'_, '_, '_>, i: usize) -> Option<ValueId> {
        match self.dynamic.get(i)? {
            Some(v) => Some(*v),
            None => Some(d.int(ctx, self.statics[i])),
        }
    }
}

/// `memref.alloca_scope` → 块（同 MLIR `AllocaScopeOpLowering`）：进入前 `llvm.intr.stacksave`，`alloca_scope.return`
/// 处 `llvm.intr.stackrestore` 后跳到后续块（有结果时另建带参数的 `continue` 块）
fn alloca_scope(ctx: &Context, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::AllocaScopeOp) -> bool {
    let t = d.t;
    let b = &mut *d.b;
    let current = b.ssa.op(o).parent_block().expect("op 在块里");
    let remaining = b.ssa.op_mut(o).split_block();
    let results = b.ssa.op(o).results().to_vec();
    let cont = if results.is_empty() {
        remaining
    } else {
        let region = b.ssa.block(remaining).parent().expect("块在 region 里");
        let k = b.index_of(remaining);
        let c = b.ssa.region_mut(region).insert_block(k);
        for &r in &results {
            let ty = b.ty(r);
            let h_ty = ty;
            b.ssa.block_mut(c).add_arg(h_ty, None);
        }
        b.op(&llvm::BrOp { dest: remaining, ..Default::default() }, At::End(c));
        c
    };
    let blocks = b.move_region_before(x.body_region, cont);
    let h_res = t.ptr(ctx);
    let save = b.value(&llvm::StackSaveOp { res: h_res, ..Default::default() }, At::End(current));
    b.op(&llvm::BrOp { dest: blocks[0], ..Default::default() }, At::End(current));
    let last = *blocks.last().expect("作用域有块");
    if let Some(ret) = b.ssa.block(last).last_op()
        && b.ssa.op(ret).is::<memref::AllocaScopeReturnOp>()
    {
        let vals = b.ssa.op(ret).operands().to_vec();
        b.op(&llvm::StackRestoreOp { ptr: save, ..Default::default() }, At::Before(ret));
        b.op(&llvm::BrOp { dest: cont, dest_operands: vals, ..Default::default() }, At::Before(ret));
        b.ssa.op_mut(ret).erase();
    }
    let args = b.ssa.block(cont).args().to_vec();
    for (r, a) in results.into_iter().zip(args) {
        b.ssa.value_mut(r).replace_all_uses(a);
    }
    b.ssa.op_mut(o).erase();
    false
}

impl MemRefToLlvm {
    /// `memref.generic_atomic_rmw` → cmpxchg 循环（同 MLIR `GenericAtomicRMWOpLowering`）：先读旧值，循环里算新值并
    /// `cmpxchg acq_rel monotonic`，失败带着读回的值重来；浮点按同宽整数比较交换
    fn generic_atomic_rmw(&self, ctx: &Context, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::GenericAtomicRMWOp) -> Option<bool> {
        let t = self.types;
        let value_ty = t.convert(ctx, x.result);
        let cmp_ty = match ctx.ty_data(value_ty) {
            TypeData::Float(k) => ctx.int(match k {
                mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16 => 16,
                mlircontext::FloatKind::F32 => 32,
                mlircontext::FloatKind::F64 => 64,
                _ => return None,
            }),
            _ => value_ty.clone(),
        };
        let bitcast = value_ty != cmp_ty;
        let body = d.b.ssa.region(x.atomic_body).blocks()[0];
        // 同 MLIR：产出的值不是区域里的 op 定义的、也不是当前值参数时报错（"result not defined in region"），op 原样留下
        let yielded = d.b.ssa.op(d.b.ssa.block(body).last_op()?).operands()[0];
        let inside = match d.b.ssa.value(yielded).def() {
            mlircontext::Def::Result(p, _) => d.b.ssa.op(p).parent_block() == Some(body),
            mlircontext::Def::Arg(blk, _) => blk == body,
            mlircontext::Def::Forward(_) => false,
        };
        if !inside {
            return None;
        }
        let init_block = d.b.ssa.op(o).parent_block().expect("op 在块里");
        let loop_block = d.b.ssa.op_mut(o).split_block();
        let h_ty = cmp_ty;
        let loop_arg = d.b.ssa.block_mut(loop_block).add_arg(h_ty, None);
        let next = d.b.ssa.op(o).next().expect("块以终结 op 结尾");
        let end_block = d.b.ssa.op_mut(next).split_block();
        // 前半块：读旧值，跳进循环
        d.at = At::End(init_block);
        let (m, lay) = d.desc(ctx, x.memref)?;
        let ptr = d.address(ctx, m, &lay, &x.indices);
        let mut init = d.b.value(&llvm::LoadOp { addr: ptr, res: lay.elem, ..Default::default() }, d.at);
        if bitcast {
            init = d.b.value(&llvm::BitcastOp { arg: init, res: cmp_ty, ..Default::default() }, d.at);
        }
        d.b.op(&llvm::BrOp { dest: loop_block, dest_operands: alloc::vec![init], ..Default::default() }, d.at);
        // 循环：算新值（区域里的 op 挪过来），cmpxchg
        d.at = At::Before(o);
        let cur = if bitcast { d.b.value(&llvm::BitcastOp { arg: loop_arg, res: value_ty, ..Default::default() }, d.at) } else { loop_arg };
        let cur_arg = d.b.ssa.block(body).args()[0];
        let cur_old_ty = d.b.ty(cur_arg);
        let cur_back = d.b.cast_to(cur, cur_old_ty, d.at);
        d.b.ssa.value_mut(cur_arg).replace_all_uses(cur_back);
        let term = d.b.ssa.block(body).last_op().expect("区域以 atomic_yield 结尾");
        let yielded = d.b.ssa.op(term).operands()[0];
        for op in d.b.ssa.block(body).ops().collect::<Vec<_>>() {
            if op != term {
                d.b.ssa.op_mut(op).move_to(d.at);
            }
        }
        let mut result = d.b.cast_to(yielded, value_ty, d.at);
        if bitcast {
            result = d.b.value(&llvm::BitcastOp { arg: result, res: cmp_ty, ..Default::default() }, d.at);
        }
        let pair = super::arith_to_llvm::llvm_struct(ctx, &[cmp_ty.clone(), Ty::I1]);
        let h_res = pair;
        let cx = d.b.value(
            &llvm::AtomicCmpXchgOp {
                ptr,
                cmp: loop_arg,
                val: result,
                success_ordering: llvm::AtomicOrdering::AcqRel,
                failure_ordering: llvm::AtomicOrdering::Monotonic,
                res: h_res,
                ..Default::default()
            },
            d.at,
        );
        let mut loaded = d.get(ctx, cx, &[0], cmp_ty);
        let ok = d.get(ctx, cx, &[1], Ty::I1);
        d.b.op(&llvm::CondBrOp { condition: ok, true_dest: end_block, false_dest: loop_block, false_dest_operands: alloc::vec![loaded], ..Default::default() }, d.at);
        if bitcast {
            loaded = d.b.value(&llvm::BitcastOp { arg: loaded, res: value_ty, ..Default::default() }, At::Start(end_block));
        }
        let old = d.b.ssa.op(o).results()[0];
        let old_ty = d.b.ty(old);
        let back = d.b.cast_to(loaded, old_ty, At::Start(end_block));
        let back = if back == loaded { loaded } else { back };
        d.b.ssa.value_mut(old).replace_all_uses(back);
        d.b.ssa.op_mut(o).erase();
        Some(false)
    }
}

/// `memref.global` 的 llvm 类型：元素类型按各维从内到外套 `!llvm.array`（形状须静态）
fn global_type(ctx: &Context, lay: &Layout) -> Option<Ty> {
    let mut ty = lay.elem.clone();
    for n in lay.sizes.iter().rev() {
        ty = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.array<{} x {ty}>", (*n)?, ty = Printer::type_text(ctx, ty)));
    }
    Some(ty)
}

impl MemRefToLlvm {
    /// `memref.memory_space_cast`（同 MLIR `MemorySpaceCastOpLowering`）：有秩时两个指针 `addrspacecast` 后重新打包；
    /// 无秩时按秩在栈上开一块新的有秩描述符，指针 `addrspacecast` 后写进去，偏移、大小、步长整块 `memcpy`
    fn memory_space_cast(&self, ctx: &Context, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::MemorySpaceCastOp) -> Option<bool> {
        let t = self.types;
        if let Some(out) = Layout::of(ctx, &t, x.dest) {
            let (m, lay) = d.desc(ctx, x.source)?;
            let rank = lay.sizes.len();
            let allocated = d.get(ctx, m, &[0], lay.ptr.clone());
            let aligned = d.get(ctx, m, &[1], lay.ptr.clone());
            let offset = d.get(ctx, m, &[2], t.index(ctx));
            let sizes: Vec<ValueId> = (0..rank).map(|i| d.get(ctx, m, &[3, i as i64], t.index(ctx))).collect();
            let strides: Vec<ValueId> = (0..rank).map(|i| d.get(ctx, m, &[4, i as i64], t.index(ctx))).collect();
            let allocated = d.addrspacecast(allocated, out.ptr.clone());
            let aligned = d.addrspacecast(aligned, out.ptr.clone());
            let v = d.build(ctx, rank, out.space, allocated, aligned, offset, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if !t.is_unranked_memref(ctx, x.dest) {
            return None;
        }
        let to_space = t.memref_space(ctx, x.dest)?;
        let (u, from_space) = d.udesc(ctx, x.source)?;
        let rank = d.get(ctx, u, &[0], t.index(ctx));
        let src = d.get(ctx, u, &[1], t.ptr(ctx));
        let ty = t.unranked_descriptor(ctx);
        let mut result = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
        result = d.set(ctx, result, &[0], rank);
        let size = d.descriptor_bytes(ctx, result);
        let mem = d.alloca_bytes(ctx, size);
        let result = d.set(ctx, result, &[1], mem);
        let from = t.ptr_in(ctx, from_space);
        let to = t.ptr_in(ctx, to_space);
        let allocated = d.load(src, from.clone());
        let g = d.gep_const(ctx, src, &[1], from);
        let aligned = d.load(g, from.clone());
        let allocated = d.addrspacecast(allocated, to.clone());
        let aligned = d.addrspacecast(aligned, to.clone());
        d.store(allocated, mem);
        let g = d.gep_const(ctx, mem, &[1], to);
        d.store(aligned, g);
        let src_idx = d.gep_const(ctx, src, &[2], from);
        let dst_idx = d.gep_const(ctx, mem, &[2], to);
        let skip = d.int(ctx, 2 * t.pointer_bytes());
        let len = d.sub(ctx, size, skip);
        d.memcpy(ctx, dst_idx, src_idx, len);
        self.finish(d, o, result);
        Some(false)
    }

    /// 形状 memref 长度未知的 `memref.reshape` → 无秩结果（同 MLIR `MemRefReshapeOpLowering`）：秩 = 形状的长度，
    /// 栈上开一块有秩描述符，写入源的指针与偏移，再用循环从内到外抄大小、累乘步长：
    /// `init → cond(i = 秩 - 1, 步长 = 1)`；`cond`: `i >= 0` 进 `body` 否则到后续块；`body` 写第 `i` 维后回 `cond`
    fn reshape_unranked(&self, ctx: &Context, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::ReshapeOp, sh: ValueId, shl: &Layout) -> Option<bool> {
        let t = self.types;
        if !t.is_unranked_memref(ctx, x.result) {
            return None;
        }
        let space = t.memref_space(ctx, x.result)?;
        let rank = d.get(ctx, sh, &[3, 0], t.index(ctx));
        let ty = t.unranked_descriptor(ctx);
        let mut target = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
        target = d.set(ctx, target, &[0], rank);
        let size = d.descriptor_bytes(ctx, target);
        let mem = d.alloca_bytes(ctx, size);
        let target = d.set(ctx, target, &[1], mem);
        let (allocated, aligned, offset) = d.pointers(ctx, x.source)?;
        let ep = t.ptr_in(ctx, space);
        d.store(allocated, mem);
        let g = d.gep_const(ctx, mem, &[1], ep);
        d.store(aligned, g);
        let g = d.gep_const(ctx, mem, &[2], ep);
        d.store(offset, g);
        let header = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.struct<({ep}, {ep}, {i}, {i})>", i = Printer::type_text(ctx, t.index(ctx)), ep = Printer::type_text(ctx, ep)));
        let sizes_base = d.gep_const(ctx, mem, &[0, 3], header);
        let strides_base = d.gep(ctx, sizes_base, rank, t.index(ctx));
        let shape_ptr = d.get(ctx, sh, &[1], shl.ptr.clone());
        let one = d.int(ctx, 1);
        let start = d.sub(ctx, rank, one);
        // 拆块：o 及其后的 op 进后续块，中间插 cond、body
        let init = d.b.ssa.op(o).parent_block().expect("op 在块里");
        let rest = d.b.ssa.op_mut(o).split_block();
        let region = d.b.ssa.block(rest).parent().expect("块在 region 里");
        let k = d.b.index_of(rest);
        let cond = d.b.ssa.region_mut(region).insert_block(k);
        let body = d.b.ssa.region_mut(region).insert_block(k + 1);
        let h_ty = t.index(ctx);
        let i = d.b.ssa.block_mut(cond).add_arg(h_ty, None);
        let h_ty = t.index(ctx);
        let stride = d.b.ssa.block_mut(cond).add_arg(h_ty, None);
        d.b.op(&llvm::BrOp { dest: cond, dest_operands: alloc::vec![start, one], ..Default::default() }, At::End(init));
        d.at = At::End(cond);
        let zero = d.int(ctx, 0);
        let pred = d.b.value(&llvm::ICmpOp { lhs: i, rhs: zero, predicate: llvm::ICmpPredicate::Sge, res: Ty::I1, ..Default::default() }, d.at);
        d.b.op(&llvm::CondBrOp { condition: pred, true_dest: body, false_dest: rest, ..Default::default() }, d.at);
        d.at = At::End(body);
        let g = d.gep(ctx, shape_ptr, i, shl.elem);
        let n = d.load(g, t.index(ctx));
        let g = d.gep(ctx, sizes_base, i, t.index(ctx));
        d.store(n, g);
        let g = d.gep(ctx, strides_base, i, t.index(ctx));
        d.store(stride, g);
        let next = d.mul(ctx, stride, n);
        let dec = d.sub(ctx, i, one);
        d.b.op(&llvm::BrOp { dest: cond, dest_operands: alloc::vec![dec, next], ..Default::default() }, d.at);
        d.at = At::Before(o);
        self.finish(d, o, target);
        Some(false)
    }
}

/// 可选布尔属性为真（`nontemporal` / `invariant`）
fn is_true(ctx: &Context, a: &Option<Attr>) -> bool {
    matches!(a.map(|x| ctx.attr_data(x)), Some(AttrData::Bool(true)) | Some(AttrData::Unit))
}

/// 类型的字节数（同 MLIR 缺省数据布局 `getTypeSize`；memref 元素按描述符大小，同 `getMemRefEltSizeInBytes`）。
/// 向量按最内维向上取 2 的幂的元素数算；不认识的类型为 `None`
fn type_bytes(ctx: &Context, t: &LlvmTypes, ty: Ty) -> Option<u64> {
    let ptr = t.pointer_bytes() as u64;
    let idx = t.index_bytes() as u64;
    match ctx.ty_data(ty) {
        _ if let Some(s) = Shaped::of(ty, ctx) && Shaped::memref(ty, ctx).is_some() => Some(match &s.shape {
            Some(sh) => 2 * ptr + (1 + 2 * sh.len() as u64) * idx,
            None => idx + ptr,
        }),
        _ if let Some(s) = Shaped::of(ty, ctx) && Shaped::vector(ty, ctx).is_some() => {
            let sh = s.shape.as_ref()?;
            let dims: Vec<u64> = sh.iter().map(|d| match d {
                Dim::Static(n) | Dim::Scalable(n) => Some(*n as u64),
                Dim::Dynamic => None,
            }).collect::<Option<_>>()?;
            let last = *dims.last()?;
            let n = dims.iter().product::<u64>() / last.max(1) * last.next_power_of_two();
            Some((n * type_bits(ctx, t, s.elem)?).div_ceil(8))
        }
        _ if llvm::LlvmPtr::of(ty, ctx).is_some() => Some(ptr),
        // 实部虚部同类型，按元素对齐后挨着放
        TypeData::Complex(e) => Some(2 * type_bytes(ctx, t, *e)?),
        _ => Some(type_bits(ctx, t, ty)?.div_ceil(8)),
    }
}

/// 标量的位数（整数、`index`、浮点）
fn type_bits(ctx: &Context, t: &LlvmTypes, ty: Ty) -> Option<u64> {
    use mlircontext::FloatKind as F;
    Some(match ctx.ty_data(ty) {
        TypeData::Integer { width, .. } => u64::from(*width),
        &TypeData::Index => u64::from(t.index_bits()),
        TypeData::Float(k) => match k {
            F::F4E2M1FN => 4,
            F::F6E2M3FN | F::F6E3M2FN => 6,
            F::BF16 | F::F16 => 16,
            F::TF32 => 19,
            F::F32 => 32,
            F::F64 => 64,
            F::F80 => 80,
            F::F128 => 128,
            _ => 8,
        },
        _ => return None,
    })
}

/// `root` 所在模块（`root` 本身是模块就是它）里的 `func.func` 名。运行时函数（`malloc` / `free`）与其中之一同名时，
/// 同 MLIR `lookupOrCreateFn`：这回不转用到它的 op，等那个函数转成 `llvm.func` 后再转
fn user_funcs(ssa: &StaticSingleAssignment<'_>, root: OpId) -> Vec<String> {
    let m = core::iter::once(root).chain(ssa.op(root).ancestors()).find(|&p| ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>());
    let Some(r) = m.and_then(|m| ssa.op(m).regions().first().copied()) else { return Vec::new() };
    ssa.region(r).blocks().iter().flat_map(|&b| ssa.block(b).ops()).filter_map(|f| ssa.op(f).get::<mlirformat::dialects::func::FuncOp>().map(|f| f.sym_name)).collect()
}
