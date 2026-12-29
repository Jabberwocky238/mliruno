//! `VectorToLlvm`：vector 方言 → llvm 方言（对应 MLIR `-convert-vector-to-llvm` 的转换阶段，即
//! `populateVectorToLLVMConversionPatterns`）。
//!
//! 一维（及 0 维，转成 `vector<1xT>`）向量直接对到 llvm 的向量指令；n 维向量是嵌套 `!llvm.array` 的一维向量。
//! 规则：`bitcast` `shuffle` `extract` `insert` `fma`（一维）`broadcast`（标量来源）`from_elements` `to_elements`
//! `step` `vscale` `scalable.insert` / `scalable.extract` `interleave` `deinterleave` `reduction`
//! （以及 `vector.mask` 包着的 `reduction`）`load` `store` `maskedload` `maskedstore` `gather` `scatter`
//! `expandload` `compressstore` `type_cast` `create_mask`（一维可伸缩）。
//! 转不了的 vector op 原样留下（同 MLIR：vector 方言不是非法方言，部分转换）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Sym, Ty, TypeData, ValueId, Context, TypeTrait};
use mlirformat::{Shaped, Printer};
use mlirformat::dialects::{llvm, vector};
use mlirformat::dialects::llvm::{IntegerOverflowFlags, LlvmArray};
use mlircontext::StaticSingleAssignment;

use super::positions;
use super::memref_to_llvm::Layout;
use super::vector_lower::{LlvmIntr, TransferReadToLoad, TransferWriteToStore, prelowering};
use super::{Cast, LlvmConst, Lowering, LlvmTypes, rename_flags};
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// `convert-vector-to-llvm` 的选项
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorToLlvmOptions {
    /// 浮点归约允许重结合（加 `reassoc` 快速数学标志）
    pub reassociate_fp_reductions: bool,
    /// 向量下标用 32 位（缺省开）
    pub force_32bit_vector_indices: bool,
    /// load / store / gather / scatter 的对齐用向量类型的首选对齐（缺省用 memref 元素类型的）
    pub use_vector_alignment: bool,
    /// `vector.load` / `vector.store` 的地址 gep 带 `inbounds|nuw`
    pub enable_gep_inbounds_nuw: bool,
    /// 行主序矩阵乘的 `contract` 直接降到 `llvm.intr.matrix.multiply`（`vector-contract-lowering=llvmintr`）
    pub contract_to_llvm_intr: bool,
    /// 二维 `transpose` 直接降到 `llvm.intr.matrix.transpose`（`vector-transpose-lowering=llvmintr`）
    pub transpose_to_llvm_intr: bool,
}

impl Default for VectorToLlvmOptions {
    fn default() -> Self {
        Self {
            reassociate_fp_reductions: false,
            force_32bit_vector_indices: true,
            use_vector_alignment: false,
            enable_gep_inbounds_nuw: false,
            contract_to_llvm_intr: false,
            transpose_to_llvm_intr: false,
        }
    }
}

/// vector → llvm
pub struct VectorToLlvm {
    /// 第一阶段（vector → vector 预降级）；`None` 时只做转换（`convert-to-llvm` 里 vector 方言的接口）
    pre: Option<Canonicalize>,
    lowering: Lowering,
    types: LlvmTypes,
}

impl Default for VectorToLlvm {
    fn default() -> Self {
        Self::new(LlvmTypes::default(), VectorToLlvmOptions::default())
    }
}

impl VectorToLlvm {
    /// 按 `types` 转换类型；`opts` 是 pass 选项
    pub fn new(types: LlvmTypes, opts: VectorToLlvmOptions) -> Self {
        let mut rules = RuleTable::new();
        let t = types;
        rules.add(Reduction(t, opts.reassociate_fp_reductions)).add(CreateMask { force_32bit: opts.force_32bit_vector_indices });
        rules.add(Load(t, opts)).add(MaskedLoad(t, opts)).add(Store(t, opts)).add(MaskedStore(t, opts));
        rules.add(Gather(t, opts)).add(Scatter(t, opts));
        rules.add(BitCast(t)).add(Shuffle(t)).add(Extract(t)).add(Fma(t)).add(Insert(t)).add(TypeCast(t)).add(VScale(t));
        rules.add(ExpandLoad(t)).add(CompressStore(t)).add(Broadcast(t)).add(ScalableInsert(t)).add(ScalableExtract(t));
        rules.add(MaskedReduction(t)).add(Interleave(t)).add(Deinterleave(t)).add(FromElements(t)).add(ToElements(t)).add(Step(t));
        rules.add(TransferReadToLoad(None)).add(TransferWriteToStore(None));
        let mut pre = Canonicalize::new().top_down(false);
        let intr = LlvmIntr { contract: opts.contract_to_llvm_intr, transpose: opts.transpose_to_llvm_intr };
        *pre.rules_mut() = prelowering(opts.force_32bit_vector_indices, intr);
        Self { pre: Some(pre), lowering: Lowering::partial(rules, &["vector"]), types }
    }

    /// 只做转换、不做第一阶段的预降级（MLIR `VectorToLLVMDialectInterface`，`convert-to-llvm` 用）
    pub fn conversion_only(mut self) -> Self {
        self.pre = None;
        self
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl Pass for VectorToLlvm {
    fn name(&self) -> &str {
        "convert-vector-to-llvm"
    }

    /// `vector.print` 要往模块里加运行时函数声明与字符串全局量，须在模块上跑
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if let Some(pre) = &self.pre {
            pre.run(cx, ssa, op, exec)?;
        }
        lower_prints(cx, ssa, op, &self.types);
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

// ---------------------------------------------------------------- vector.print

/// 模块里所有 `vector.print`（同 MLIR `VectorPrintOpConversion`）：标量按类型调 `printI64` / `printU64` / `printF32` /
/// `printF64` / `printF16` / `printBF16`，再按标点调 `printNewline` 等；`str` 建私有常量全局量后调 `printString`。
/// 用到的函数声明（与全局量）插在模块最前面，后建的在前（同 MLIR `lookupOrCreateFn`）。转不了的（向量、其它类型）原样留下
fn lower_prints(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, module: OpId, t: &LlvmTypes) {
    let ctx = cx.ctx();
    use mlircontext::At;
    let Some(&r) = ssa.op(module).regions().first() else { return };
    let Some(&top) = ssa.region(r).blocks().first() else { return };
    let prints: Vec<OpId> = super::Split::ops_within(ssa, module, &[]).into_iter().filter(|&o| ssa.op(o).is::<vector::PrintOp>()).collect();
    if prints.is_empty() {
        return;
    }
    let mut b = super::Build::new(ssa, cx.dialects());
    for p in prints {
        let Some(x) = b.ssa.op(p).get::<vector::PrintOp>() else { continue };
        let at = At::Before(p);
        if let Some(&src) = x.source.first() {
            let ty = b.ssa.value(src).ty().clone();
            if rank(ctx, ty).is_some() {
                continue;
            }
            // (函数名, 换算)：换算 0 无、1 零扩展、2 符号扩展、3 按位转 i16
            let (name, conv) = match ctx.ty_data(ty) {
                TypeData::Float(mlircontext::FloatKind::F32) => ("printF32", 0),
                TypeData::Float(mlircontext::FloatKind::F64) => ("printF64", 0),
                TypeData::Float(mlircontext::FloatKind::F16) => ("printF16", 3),
                TypeData::Float(mlircontext::FloatKind::BF16) => ("printBF16", 3),
                &TypeData::Index => ("printU64", 0),
                TypeData::Integer { signedness: mlircontext::Signedness::Unsigned, width } if *width <= 64 => ("printU64", if *width < 64 { 1 } else { 0 }),
                TypeData::Integer { width, .. } if *width <= 64 => ("printI64", if *width == 1 { 1 } else if *width < 64 { 2 } else { 0 }),
                _ => continue,
            };
            let arg_ty = match (conv, name) {
                (3, _) => Ty::I16,
                (_, "printF32" | "printF64") => ty.clone(),
                _ => Ty::I64,
            };
            declare(&mut b, t, top, name, &[arg_ty]);
            let conv_ty = t.convert(ctx, ty);
            let mut v = b.cast_to(src, conv_ty, at);
            v = match conv {
                1 => b.value(&mlirformat::dialects::arith::ExtUI { input: v, out: mlircontext::Ty::I64, ..Default::default() }, at),
                2 => b.value(&mlirformat::dialects::arith::ExtSI { input: v, out: mlircontext::Ty::I64, ..Default::default() }, at),
                3 => b.value(&llvm::BitcastOp { arg: v, res: mlircontext::Ty::I16, ..Default::default() }, at),
                _ => v,
            };
            call(&mut b, name, &[v], at);
        }
        if let Some(AttrData::Str { text: lit, .. }) = x.string_literal.map(|x| ctx.attr_data(x)) {
            let mut bytes = unescape(ctx.sym_str(*lit));
            bytes.push(0);
            let gname = unique_symbol(b.ssa, top, "vector_print_str");
            let arr = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.array<{} x i8>", bytes.len()));
            let body: Vec<String> = bytes.iter().map(|c| alloc::format!("{c}")).collect();
            let tensor = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("tensor<{}xi8>", bytes.len()));
            let value = AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<[{}]>", body.join(", "))), ty: Some(tensor) };
            b.op(
                &llvm::GlobalOp {
                    global_type: arr.clone(),
                    constant: true,
                    sym_name: gname.clone(),
                    linkage: mlirformat::Linkage::Private,
                    value: Some(ctx.attr(value)),
                    addr_space: Some(ctx.attr(AttrData::int(i128::from(0), Some(Ty::I32)))),
                    ..Default::default()
                },
                At::Start(top),
            );
            let h_res = t.ptr(ctx);
            let addr = b.value(&llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&gname)]).into())), res: h_res, ..Default::default() }, at);
            let h_res = t.ptr(ctx);
            let g = b.value(
                &llvm::GEPOp {
                    base: addr,
                    dynamic_indices: Vec::new(),
                    raw_constant_indices: ctx.dense_array(32, &[0]),
                    elem_type: ctx.attr(AttrData::Type(arr)),
                    res: h_res,
                    ..Default::default()
                },
                at,
            );
            declare(&mut b, t, top, "printString", &[t.ptr(ctx)]);
            call(&mut b, "printString", &[g], at);
        } else {
            let punct = match &x.punctuation {
                Some(AttrData::Extended { ext, .. }) => String::from(ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>').trim()),
                _ => String::from("newline"),
            };
            let name = match punct.as_str() {
                "close" => Some("printClose"),
                "open" => Some("printOpen"),
                "comma" => Some("printComma"),
                "newline" => Some("printNewline"),
                _ => None,
            };
            if let Some(name) = name {
                declare(&mut b, t, top, name, &[]);
                call(&mut b, name, &[], at);
            }
        }
        b.ssa.op_mut(p).erase();
    }
}

/// 模块顶层已有的符号名
fn symbol_names(ssa: &StaticSingleAssignment<'_>, top: mlircontext::BlockId) -> Vec<String> {
    let ctx = ssa.ctx();
    ssa.block(top).ops()
        .filter_map(|o| {
            let op = ssa.op(o).data();
            match ctx.attr_data(op.prop_or_attr(ssa.ctx(), "sym_name")?) {
                AttrData::Str { text: lit, .. } => Some(String::from(ctx.sym_str(*lit))),
                _ => None,
            }
        })
        .collect()
}

/// 不与模块里已有符号重名的名字（同 MLIR `ensureSymbolNameIsUnique`：重名时加 `_0`、`_1`…）
fn unique_symbol(ssa: &StaticSingleAssignment<'_>, top: mlircontext::BlockId, base: &str) -> String {
    let names = symbol_names(ssa, top);
    let mut name = String::from(base);
    let mut k = 0;
    while names.iter().any(|n| *n == name) {
        name = alloc::format!("{base}_{k}");
        k += 1;
    }
    name
}

/// 没有就在模块最前面加 `llvm.func @name(args)`（无返回值）
fn declare(b: &mut super::Build<'_, '_>, t: &LlvmTypes, top: mlircontext::BlockId, name: &str, args: &[Ty]) {
    let ctx = &b.ssa.ctx().clone();
    if symbol_names(b.ssa, top).iter().any(|n| n == name) {
        return;
    }
    let ty = t.func_type(ctx, args, &[]);
    b.op(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(&name), function_type: ctx.attr(AttrData::Type(ty)), ..Default::default() }, mlircontext::At::Start(top));
}

fn call(b: &mut super::Build<'_, '_>, name: &str, args: &[ValueId], at: mlircontext::At) {
    let ctx = &b.ssa.ctx().clone();
    b.op(
        &llvm::CallOp {
            callee_operands: args.to_vec(),
            callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name)]).into()))),
            op_bundle_sizes: ctx.dense_array::<usize>(32, &[]),
            ..Default::default()
        },
        at,
    );
}

/// 字符串字面量的转义（`\n`、`\\`、`\"`、两位十六进制）还原成字节
fn unescape(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            match b[i + 1] {
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'"' => out.push(b'"'),
                b'\\' => out.push(b'\\'),
                _ if i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() => {
                    let h = core::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0);
                    out.push(h);
                    i += 3;
                    continue;
                }
                c => out.push(c),
            }
            i += 2;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

// ---------------------------------------------------------------- 小工具

/// 向量类型的形状（全部维大小，可伸缩维取基数）与是否可伸缩；不是向量为 `None`
fn vshape(ctx: &Context, ty: Ty) -> Option<(Vec<i64>, bool)> {
    let s = Shaped::of(Shaped::vector(ty, ctx)?, ctx);
    let mut scalable = false;
    let dims = s
        .shape
        .as_ref()?
        .iter()
        .map(|d| match d {
            Dim::Static(n) => Some(n),
            Dim::Scalable(n) => {
                scalable = true;
                Some(n)
            }
            Dim::Dynamic => None,
        })
        .collect::<Option<Vec<i64>>>()?;
    Some((dims, scalable))
}

fn rank(ctx: &Context, ty: Ty) -> Option<usize> {
    vshape(ctx, ty).map(|(d, _)| d.len())
}

/// `DenseArray` 属性的各项
fn dense_values(ctx: &Context, a: Attr) -> Vec<i64> {
    match ctx.attr_data(a) {
        AttrData::DenseArray { values, .. } => values.to_vec(),
        _ => Vec::new(),
    }
}

/// 下标常量（同 MLIR `insertOne` / `extractOne`：`index` 属性、转换后的 `index` 类型）
fn extract_one(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, v: ValueId, elem: Ty, rank: usize, pos: i64, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    if rank <= 1 {
        let c = LlvmConst::new(rw, op).index(ctx, t, pos);
        let h_res = elem;
        return Cast::make(rw, op, &llvm::ExtractElementOp { vector: v, position: c, res: h_res, ..Default::default() });
    }
    let h_res = elem;
    Cast::make(rw, op, &llvm::ExtractValueOp { container: v, position: positions(ctx, &[pos]), res: h_res, ..Default::default() })
}

fn insert_one(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, into: ValueId, v: ValueId, ty: Ty, rank: usize, pos: i64, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    if rank == 1 {
        let c = LlvmConst::new(rw, op).index(ctx, t, pos);
        let h_res = ty;
        return Cast::make(rw, op, &llvm::InsertElementOp { vector: into, value: v, position: c, res: h_res, ..Default::default() });
    }
    let h_res = ty;
    Cast::make(rw, op, &llvm::InsertValueOp { container: into, value: v, position: positions(ctx, &[pos]), res: h_res, ..Default::default() })
}

fn is_array(ctx: &Context, ty: Ty) -> bool {
    LlvmArray::of(ty, ctx).map(|a| a.len).is_some()
}

/// 标量类型的字节数与首选对齐（同 LLVM 缺省数据布局：整数、浮点按大小向上取 2 的幂；向量按整个向量的大小）
fn pref_align(ctx: &Context, t: &LlvmTypes, ty: Ty) -> Option<u64> {
    let bits: u64 = match ctx.ty_data(ty) {
        TypeData::Integer { width, .. } => u64::from(width),
        &TypeData::Index => u64::from(t.index_bits()),
        TypeData::Float(k) => {
            use mlircontext::FloatKind as F;
            match k {
                F::BF16 | F::F16 => 16,
                F::F32 => 32,
                F::F64 => 64,
                F::F80 | F::F128 => 128,
                _ => 8,
            }
        }
        _ if let Some(s) = Shaped::of(ty, ctx) && Shaped::vector(ty, ctx).is_some() => {
            let (dims, _) = vshape(ctx, ty)?;
            let n: i64 = dims.iter().product();
            let eb = match ctx.ty_data(s.elem) {
                TypeData::Integer { width, .. } => u64::from(width),
                e => pref_align(ctx, t, ctx.ty(*e))? * 8,
            };
            return Some(((n as u64 * eb).div_ceil(8)).next_power_of_two().max(1));
        }
        TypeData::Extended(e) if e.name == "llvm.ptr" => u64::from(t.pointer_bytes() as u32) * 8,
        _ => return None,
    };
    Some(bits.div_ceil(8).next_power_of_two().max(1))
}

/// 对齐：显式给了用它，否则（同 MLIR `getVectorToLLVMAlignment`）用向量类型或 memref 元素类型的首选对齐
fn alignment(ctx: &Context, t: &LlvmTypes, explicit: &Option<Attr>, vty: Ty, mty: Ty, use_vector: bool) -> Option<u64> {
    if let Some(x @ AttrData::Int { .. }) = explicit.map(|x| ctx.attr_data(x))
        && let Some(a) = x.as_i64().and_then(|v| u64::try_from(v).ok())
        && a != 0
    {
        return Some(a);
    }
    if use_vector {
        return pref_align(ctx, t, vty);
    }
    let Some(s) = Shaped::of(mty, ctx) else { return None };
    pref_align(ctx, t, s.elem)
}

/// memref `mem` 在 `indices` 处的元素地址（MLIR `getStridedElementPtr`，操作数先转成描述符 / index），`nw` 是 gep 的 no-wrap 位
pub(super) fn element_ptr(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, mem: ValueId, indices: &[ValueId], nw: u32, op: OpId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let mty = rw.ssa().value(mem).ty();
    let lay = Layout::of(ctx, types, mty)?;
    let desc = Cast::operand(rw, types, mem, op);
    let idx: Vec<_> = indices.iter().map(|&i| Cast::operand(rw, types, i, op)).collect();
    Some(strided_ptr(rw, types, &lay, desc, &idx, nw, op))
}

/// 元素地址（同 MLIR `getStridedElementPtr`）：基址 = 对齐指针（偏移非 0 时再 `gep 偏移`），
/// 下标按步长乘加（步长为 1 的不乘），最后 `gep`；`nw` 是 gep 的 no-wrap 位（1 inbounds、2 nusw、4 nuw）
pub(super) fn strided_ptr(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lay: &Layout, desc: ValueId, indices: &[ValueId], nw: u32, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let elem = lay.elem.clone();
    let ptr = lay.ptr.clone();
    let h_res = ptr;
    let mut base = Cast::make(rw, op, &llvm::ExtractValueOp { container: desc, position: positions(ctx, &[1]), res: h_res, ..Default::default() });
    if lay.offset != Some(0) {
        let off = match lay.offset {
            Some(o) => LlvmConst::new(rw, op).index(ctx, t, o),
            None => {
                let h_res = t.index(ctx);
                Cast::make(rw, op, &llvm::ExtractValueOp { container: desc, position: positions(ctx, &[2]), res: h_res, ..Default::default() })
            }
        };
        base = gep(rw, base, off, &elem, &ptr, 0, op);
    }
    // nusw → nsw、nuw → nuw
    let flags = ((IntegerOverflowFlags::none | (if nw & 2 != 0 { IntegerOverflowFlags::nsw } else { IntegerOverflowFlags::none })) | (if nw & 4 != 0 { IntegerOverflowFlags::nuw } else { IntegerOverflowFlags::none }));
    let mut acc: Option<ValueId> = None;
    for (i, &x) in indices.iter().enumerate() {
        let term = if lay.strides[i] == Some(1) {
            x
        } else {
            let s = match lay.strides[i] {
                Some(n) => LlvmConst::new(rw, op).index(ctx, t, n),
                None => {
                    let h_res = t.index(ctx);
                    Cast::make(rw, op, &llvm::ExtractValueOp { container: desc, position: positions(ctx, &[4, i as i64]), res: h_res, ..Default::default() })
                }
            };
            let h_res = t.index(ctx);
            Cast::make(rw, op, &llvm::MulOp { lhs: x, rhs: s, overflow_flags: flags, res: h_res, ..Default::default() })
        };
        acc = Some(match acc {
            Some(a) => {
                let h_res = t.index(ctx);
                Cast::make(rw, op, &llvm::AddOp { lhs: a, rhs: term, overflow_flags: flags, res: h_res, ..Default::default() })
            }
            None => term,
        });
    }
    match acc {
        Some(idx) => gep(rw, base, idx, &elem, &ptr, nw, op),
        None => base,
    }
}

/// `getelementptr base[idx]`（元素 `elem`，结果 `res`）
pub(super) fn gep(rw: &mut Rewriter<'_, '_>, base: ValueId, idx: ValueId, elem: Ty, res: Ty, nw: u32, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let no_wrap_flags = (nw != 0).then(|| ctx.attr(AttrData::int(i128::from(i64::from(nw)), Some(Ty::I32))));
    Cast::make(
        rw,
        op,
        &llvm::GEPOp {
            base,
            dynamic_indices: alloc::vec![idx],
            raw_constant_indices: ctx.dense_array(32, &[-2147483648]),
            elem_type: ctx.attr(AttrData::Type(elem.clone())),
            no_wrap_flags,
            res: res,
            ..Default::default()
        },
    )
}

/// memref 是否支持（同 MLIR `isMemRefTypeSupported`：最内维步长为 1，地址空间是整数）
fn memref_layout(ctx: &Context, t: &LlvmTypes, ty: Ty) -> Option<Layout> {
    let lay = Layout::of(ctx, t, ty)?;
    if lay.strides.last().is_some_and(|s| *s != Some(1)) {
        return None;
    }
    Some(lay)
}

// ---------------------------------------------------------------- 规则

struct BitCast(LlvmTypes);
impl<'a> Rule<'a> for BitCast {
    type Root = vector::BitCastOp;
    fn rewrite(&self, r: &vector::BitCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if rank(ctx, r.result).is_none_or(|n| n > 1) {
            return false;
        }
        let arg = Cast::operand(rw, &self.0, r.source, op);
        Cast::replace_with(rw, op, &llvm::BitcastOp { arg, res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

struct Shuffle(LlvmTypes);
impl<'a> Rule<'a> for Shuffle {
    type Root = vector::Shuffle;
    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let v1_ty = rw.ty_of(r.v1);
        let v2_ty = rw.ty_of(r.v2);
        let Some(rk) = rank(ctx, r.vector) else { return false };
        let llvm_ty = t.convert(ctx, r.vector);
        let mask = dense_values(ctx, r.mask);
        let v1 = Cast::operand(rw, t, r.v1, op);
        let v2 = Cast::operand(rw, t, r.v2, op);
        if rk <= 1 && v1_ty == v2_ty {
            let mask = ctx.dense_array(32, &mask[..]);
            let h_res = llvm_ty;
            return Cast::replace_with(rw, op, &llvm::ShuffleVectorOp { v1, v2, mask, res: h_res, ..Default::default() });
        }
        let Some(v1_dim) = vshape(ctx, v1_ty).and_then(|(d, _)| d.first().copied()) else { return false };
        let Some(elem) = sub_type(ctx, t, r.vector, 1) else { return false };
        let mut ins = Cast::make(rw, op, &llvm::PoisonOp { res: llvm_ty, ..Default::default() });
        for (k, &m) in mask.iter().enumerate() {
            let (src, p) = if m >= v1_dim { (v2, m - v1_dim) } else { (v1, m) };
            let e = extract_one(rw, t, src, elem, rk, p, op);
            ins = insert_one(rw, t, ins, e, llvm_ty, rk, k as i64, op);
        }
        Cast::replace(rw, op, &[ins]);
        true
    }
}

/// 下标：静态的为 `Ok(值)`，动态的为 `Err(转换后的值)`
fn mixed_positions(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, stat: Attr, dynamic: &[ValueId], op: OpId) -> Vec<Result<i64, ValueId>> {
    let ctx = rw.ctx();
    let dyns: Vec<ValueId> = dynamic.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
    let mut k = 0;
    dense_values(ctx, stat)
        .into_iter()
        .map(|p| {
            if p == i64::MIN {
                k += 1;
                Err(dyns[k - 1])
            } else {
                Ok(p)
            }
        })
        .collect()
}

/// 下标值（同 MLIR `getAsLLVMValue`：静态的建 `i64` 常量）
fn position_value(rw: &mut Rewriter<'_, '_>, p: Result<i64, ValueId>, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    match p {
        Ok(n) => LlvmConst::new(rw, op).int(ctx, Ty::I64, n),
        Err(v) => v,
    }
}

struct Extract(LlvmTypes);
impl<'a> Rule<'a> for Extract {
    type Root = vector::ExtractOp;
    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let src_ty = rw.ty_of(r.source);
        let Some(src_rank) = rank(ctx, src_ty) else { return false };
        let res_ty = t.convert(ctx, r.result);
        let source = Cast::operand(rw, t, r.source, op);
        let mut pos = mixed_positions(rw, t, r.static_position, &r.dynamic_position, op);
        let aggregate = src_rank >= 2;
        let scalar = pos.len() == src_rank;
        if src_rank == 0 {
            // 0 维转成了 `vector<1xT>`：补一个下标 0（`index` 转换后类型的 0）
            pos.push(Ok(0));
        }
        let mut v = source;
        if aggregate {
            let agg = if scalar { &pos[..pos.len() - 1] } else { &pos[..] };
            let Some(stat) = agg.iter().map(|p| p.ok()).collect::<Option<Vec<i64>>>() else { return false };
            let ty = if scalar { sub_type(ctx, t, src_ty, stat.len()) } else { Some(res_ty.clone()) };
            let Some(ty) = ty else { return false };
            let h_res = ty;
            v = Cast::make(rw, op, &llvm::ExtractValueOp { container: v, position: positions(ctx, &stat), res: h_res, ..Default::default() });
        }
        if scalar {
            let last = *pos.last().expect("至少一个下标");
            let p = if src_rank == 0 { index_const_typed(rw, t, 0, op) } else { position_value(rw, last, op) };
            let h_res = res_ty;
            v = Cast::make(rw, op, &llvm::ExtractElementOp { vector: v, position: p, res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 0 维补的下标：`getZeroAttr(index 转换后的类型)`，即 `0 : i64` 常量
fn index_const_typed(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, v: i64, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    LlvmConst::new(rw, op).int(ctx, &t.index(ctx), v)
}

/// 向量类型去掉前 `n` 维后转换的类型（n 维向量的嵌套数组剥 `n` 层）；剩 0 维时是元素类型
fn sub_type(ctx: &Context, t: &LlvmTypes, vty: Ty, n: usize) -> Option<Ty> {
    let Some(s) = Shaped::of(vty, ctx) else { return None };
    let shape = s.shape.as_ref()?;
    if n > shape.len() {
        return None;
    }
    if n == shape.len() {
        return Some(t.convert(ctx, s.elem));
    }
    let mut sub = s.clone();
    sub.shape = Some(shape[n..].iter().cloned().collect());
    Some(t.convert(ctx, &TypeData::Shaped(alloc::boxed::Box::new(sub))))
}

struct Insert(LlvmTypes);
impl<'a> Rule<'a> for Insert {
    type Root = vector::InsertOp;
    fn rewrite(&self, r: &vector::InsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let dest_ty = rw.ty_of(r.dest);
        let Some(dest_rank) = rank(ctx, dest_ty) else { return false };
        let res_ty = t.convert(ctx, dest_ty);
        let value = Cast::operand(rw, t, r.value_to_store, op);
        let dest = Cast::operand(rw, t, r.dest, op);
        let pos = mixed_positions(rw, t, r.static_position, &r.dynamic_position, op);
        let nested = is_array(ctx, res_ty);
        let innermost = pos.len() == dest_rank;
        let agg = if innermost && !pos.is_empty() { &pos[..pos.len() - 1] } else { &pos[..] };
        let agg_static: Option<Vec<i64>> = agg.iter().map(|p| p.ok()).collect();
        let mut src = value;
        if innermost {
            let into = if nested {
                let Some(stat) = agg_static.clone() else { return false };
                let Some(ty) = sub_type(ctx, t, dest_ty, stat.len()) else { return false };
                let h_res = ty;
                Cast::make(rw, op, &llvm::ExtractValueOp { container: dest, position: positions(ctx, &stat), res: h_res, ..Default::default() })
            } else {
                dest
            };
            let p = if dest_rank == 0 { index_const_typed(rw, t, 0, op) } else { position_value(rw, *pos.last().expect("至少一个下标"), op) };
            let ty = rw.ssa().value(into).ty();
            src = Cast::make(rw, op, &llvm::InsertElementOp { vector: into, value, position: p, res: ty, ..Default::default() });
        }
        let mut result = src;
        if nested {
            let Some(stat) = agg_static else { return false };
            let h_res = res_ty;
            result = Cast::make(rw, op, &llvm::InsertValueOp { container: dest, value: src, position: positions(ctx, &stat), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[result]);
        true
    }
}

struct Fma(LlvmTypes);
impl<'a> Rule<'a> for Fma {
    type Root = vector::FMAOp;
    fn rewrite(&self, r: &vector::FMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if rank(ctx, r.result).is_none_or(|n| n > 1) {
            return false;
        }
        let a = Cast::operand(rw, &self.0, r.lhs, op);
        let b = Cast::operand(rw, &self.0, r.rhs, op);
        let c = Cast::operand(rw, &self.0, r.acc, op);
        Cast::replace_with(rw, op, &llvm::FMulAddOp { a, b, c, res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

struct ScalableInsert(LlvmTypes);
impl<'a> Rule<'a> for ScalableInsert {
    type Root = vector::ScalableInsertOp;
    fn rewrite(&self, r: &vector::ScalableInsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let srcvec = Cast::operand(rw, &self.0, r.value_to_store, op);
        let dstvec = Cast::operand(rw, &self.0, r.dest, op);
        let res_id = rw.ssa().value(dstvec).ty();
        let pos = match ctx.attr_data(r.pos) {
            AttrData::Int { .. } => ctx.attr(AttrData::int(i128::from(ctx.attr_data(r.pos).as_i64().unwrap_or(0)), Some(Ty::I64))),
            a => ctx.attr(a.clone()),
        };
        Cast::replace_with(rw, op, &llvm::VectorInsertOp { dstvec, srcvec, pos, res: res_id, ..Default::default() })
    }
}

struct ScalableExtract(LlvmTypes);
impl<'a> Rule<'a> for ScalableExtract {
    type Root = vector::ScalableExtractOp;
    fn rewrite(&self, r: &vector::ScalableExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let srcvec = Cast::operand(rw, &self.0, r.source, op);
        let pos = match ctx.attr_data(r.pos) {
            AttrData::Int { .. } => ctx.attr(AttrData::int(i128::from(ctx.attr_data(r.pos).as_i64().unwrap_or(0)), Some(Ty::I64))),
            a => ctx.attr(a.clone()),
        };
        Cast::replace_with(rw, op, &llvm::VectorExtractOp { srcvec, pos, res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

struct VScale(LlvmTypes);
impl<'a> Rule<'a> for VScale {
    type Root = vector::VectorScaleOp;
    fn rewrite(&self, r: &vector::VectorScaleOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        Cast::replace_with(rw, op, &llvm::VScaleOp { res: self.0.convert(ctx, r.res), ..Default::default() })
    }
}

struct Step(LlvmTypes);
impl<'a> Rule<'a> for Step {
    type Root = vector::StepOp;
    fn rewrite(&self, r: &vector::StepOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        Cast::replace_with(rw, op, &llvm::StepVectorOp { res: self.0.convert(ctx, r.result), ..Default::default() })
    }
}

struct Broadcast(LlvmTypes);
impl<'a> Rule<'a> for Broadcast {
    type Root = vector::BroadcastOp;
    fn rewrite(&self, r: &vector::BroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        if rank(ctx, rw.ssa().value(r.source).ty()).is_some() {
            return false;
        }
        let Some((dims, _)) = vshape(ctx, r.vector) else { return false };
        let source = Cast::operand(rw, t, r.source, op);
        let llvm_ty = t.convert(ctx, r.vector);
        let zero_mask = |w: i64| AttrData::DenseArray { elem: Ty::I32, values: (0..w).map(|_| 0).collect() };
        if dims.len() <= 1 {
            let poison = Cast::make(rw, op, &llvm::PoisonOp { res: llvm_ty, ..Default::default() });
            let zero = LlvmConst::new(rw, op).int(ctx, Ty::I32, 0);
            let h_res = llvm_ty;
            let v = Cast::make(rw, op, &llvm::InsertElementOp { vector: poison, value: source, position: zero, res: h_res, ..Default::default() });
            if dims.is_empty() {
                Cast::replace(rw, op, &[v]);
                return true;
            }
            let w = dims[0];
            // `createOrFold`：单元素向量、掩码 `[0]` 折成 `v`
            let s = if w == 1 {
                v
            } else {
                let h_res = llvm_ty;
                Cast::make(rw, op, &llvm::ShuffleVectorOp { v1: v, v2: poison, mask: ctx.attr(zero_mask(w)), res: h_res, ..Default::default() })
            };
            Cast::replace(rw, op, &[s]);
            return true;
        }
        let Some(row) = sub_type(ctx, t, r.vector, dims.len() - 1) else { return false };
        let mut desc = Cast::make(rw, op, &llvm::PoisonOp { res: llvm_ty, ..Default::default() });
        let vdesc = Cast::make(rw, op, &llvm::PoisonOp { res: row, ..Default::default() });
        let zero = LlvmConst::new(rw, op).int(ctx, Ty::I32, 0);
        let h_res = row;
        let mut v = Cast::make(rw, op, &llvm::InsertElementOp { vector: vdesc, value: source, position: zero, res: h_res, ..Default::default() });
        let w = *dims.last().expect("至少两维");
        let h_res = row;
        v = Cast::make(rw, op, &llvm::ShuffleVectorOp { v1: v, v2: v, mask: ctx.attr(zero_mask(w)), res: h_res, ..Default::default() });
        let lead = &dims[..dims.len() - 1];
        let total: i64 = lead.iter().product();
        for k in 0..total {
            let mut pos = alloc::vec![0i64; lead.len()];
            let mut rem = k;
            for (p, &n) in pos.iter_mut().zip(lead).rev() {
                *p = rem % n;
                rem /= n;
            }
            let h_res = llvm_ty;
            desc = Cast::make(rw, op, &llvm::InsertValueOp { container: desc, value: v, position: positions(ctx, &pos), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[desc]);
        true
    }
}

struct Interleave(LlvmTypes);
impl<'a> Rule<'a> for Interleave {
    type Root = vector::InterleaveOp;
    fn rewrite(&self, r: &vector::InterleaveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((dims, scalable)) = vshape(ctx, r.result) else { return false };
        if dims.len() != 1 {
            return false;
        }
        let vec1 = Cast::operand(rw, &self.0, r.lhs, op);
        let vec2 = Cast::operand(rw, &self.0, r.rhs, op);
        let res = self.0.convert(ctx, r.result);
        if scalable {
            let h_res = res;
            return Cast::replace_with(rw, op, &llvm::VectorInterleave2Op { vec1, vec2, res: h_res, ..Default::default() });
        }
        let n = dims[0];
        let mask: Vec<i64> = (0..n / 2).flat_map(|i| [i, n / 2 + i]).collect();
        let mask = AttrData::DenseArray { elem: Ty::I32, values: mask.into_boxed_slice() };
        let h_res = res;
        Cast::replace_with(rw, op, &llvm::ShuffleVectorOp { v1: vec1, v2: vec2, mask: ctx.attr(mask), res: h_res, ..Default::default() })
    }
}

struct Deinterleave(LlvmTypes);
impl<'a> Rule<'a> for Deinterleave {
    type Root = vector::DeinterleaveOp;
    fn rewrite(&self, r: &vector::DeinterleaveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let Some((dims, scalable)) = vshape(ctx, r.res1) else { return false };
        if dims.len() != 1 {
            return false;
        }
        let src_ty_id = rw.ssa().value(r.source).ty();
        let src_ty = rw.ty_of(r.source);
        let source = Cast::operand(rw, t, r.source, op);
        let res = t.convert(ctx, r.res1);
        if scalable {
            let Some(packed) = t.packed(ctx, &[res.clone(), t.convert(ctx, r.res2)]) else { return false };
            let h_res = packed;
            let i = Cast::make(rw, op, &llvm::VectorDeinterleave2Op { vec: source, res: h_res, ..Default::default() });
            let h_res = res;
            let even = Cast::make(rw, op, &llvm::ExtractValueOp { container: i, position: positions(ctx, &[0]), res: h_res, ..Default::default() });
            let h_res = res;
            let odd = Cast::make(rw, op, &llvm::ExtractValueOp { container: i, position: positions(ctx, &[1]), res: h_res, ..Default::default() });
            Cast::replace(rw, op, &[even, odd]);
            return true;
        }
        let Some((src_dims, _)) = vshape(ctx, src_ty) else { return false };
        let n = src_dims[0];
        let mk = |odd: i64| AttrData::DenseArray { elem: Ty::I32, values: (0..n).filter(|i| i % 2 == odd).collect() };
        // 同 MLIR：poison 用原（未转换的）源类型；一维向量转换前后相同
        let poison = Cast::make(rw, op, &llvm::PoisonOp { res: src_ty_id, ..Default::default() });
        let h_res = res;
        let even = Cast::make(rw, op, &llvm::ShuffleVectorOp { v1: source, v2: poison, mask: ctx.attr(mk(0)), res: h_res, ..Default::default() });
        let h_res = res;
        let odd = Cast::make(rw, op, &llvm::ShuffleVectorOp { v1: source, v2: poison, mask: ctx.attr(mk(1)), res: h_res, ..Default::default() });
        Cast::replace(rw, op, &[even, odd]);
        true
    }
}

struct FromElements(LlvmTypes);
impl<'a> Rule<'a> for FromElements {
    type Root = vector::FromElementsOp;
    fn rewrite(&self, r: &vector::FromElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        if rank(ctx, r.dest).is_none_or(|n| n > 1) {
            return false;
        }
        let elems: Vec<ValueId> = r.elements.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let ty = t.convert(ctx, r.dest);
        let mut v = Cast::make(rw, op, &llvm::PoisonOp { res: ty, ..Default::default() });
        for (i, &e) in elems.iter().enumerate() {
            // 同 MLIR：`LLVM::ConstantOp::create(.., llvmIndexType, idx)` 是 `iN` 类型的整数属性
            let c = LlvmConst::new(rw, op).int(ctx, &t.index(ctx), i as i64);
            let h_res = ty;
            v = Cast::make(rw, op, &llvm::InsertElementOp { vector: v, value: e, position: c, res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct ToElements(LlvmTypes);
impl<'a> Rule<'a> for ToElements {
    type Root = vector::ToElementsOp;
    fn rewrite(&self, r: &vector::ToElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let source = Cast::operand(rw, t, r.source, op);
        let results = rw.ssa().op(op).results().to_vec();
        let mut out = Vec::with_capacity(results.len());
        for (i, &res) in results.iter().enumerate() {
            if !rw.ssa().value(res).has_uses() {
                out.push(source);
                continue;
            }
            let c = LlvmConst::new(rw, op).int(ctx, &t.index(ctx), i as i64);
            let ty = t.convert(ctx, r.elements[i]);
            let h_res = ty;
            out.push(Cast::make(rw, op, &llvm::ExtractElementOp { vector: source, position: c, res: h_res, ..Default::default() }));
        }
        Cast::replace(rw, op, &out);
        true
    }
}

struct TypeCast(LlvmTypes);
impl<'a> Rule<'a> for TypeCast {
    type Root = vector::TypeCastOp;
    fn rewrite(&self, r: &vector::TypeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let src_ty = rw.ssa().value(r.memref).ty();
        let (Some(src), Some(dst)) = (Layout::of(ctx, t, src_ty), Layout::of(ctx, t, r.result)) else { return false };
        if src.sizes.iter().any(Option::is_none) || dst.sizes.iter().any(Option::is_none) {
            return false;
        }
        let (Some(_), Some(dst_strides)) = (contiguous_strides(&src), contiguous_strides(&dst)) else { return false };
        let Some(dst_strides) = dst_strides.into_iter().collect::<Option<Vec<i64>>>() else { return false };
        let d = Cast::operand(rw, t, r.memref, op);
        let ty = t.convert(ctx, r.result);
        let i64t = Ty::I64;
        let mut v = Cast::make(rw, op, &llvm::PoisonOp { res: ty, ..Default::default() });
        let h_res = src.ptr;
        let allocated = Cast::make(rw, op, &llvm::ExtractValueOp { container: d, position: positions(ctx, &[0]), res: h_res, ..Default::default() });
        let h_res = ty;
        v = Cast::make(rw, op, &llvm::InsertValueOp { container: v, value: allocated, position: positions(ctx, &[0]), res: h_res, ..Default::default() });
        let h_res = src.ptr;
        let aligned = Cast::make(rw, op, &llvm::ExtractValueOp { container: d, position: positions(ctx, &[1]), res: h_res, ..Default::default() });
        let h_res = ty;
        v = Cast::make(rw, op, &llvm::InsertValueOp { container: v, value: aligned, position: positions(ctx, &[1]), res: h_res, ..Default::default() });
        let idx = |rw: &mut Rewriter<'_, '_>, n: i64| {
            let value = ctx.attr(AttrData::int(n as i128, Some(Ty::INDEX)));
            Cast::make(rw, op, &llvm::ConstantOp { value, res: i64t, ..Default::default() })
        };
        let zero = idx(rw, 0);
        let h_res = ty;
        v = Cast::make(rw, op, &llvm::InsertValueOp { container: v, value: zero, position: positions(ctx, &[2]), res: h_res, ..Default::default() });
        for (i, size) in dst.sizes.iter().enumerate() {
            let s = idx(rw, size.unwrap_or(0));
            let h_res = ty;
            v = Cast::make(rw, op, &llvm::InsertValueOp { container: v, value: s, position: positions(ctx, &[3, i as i64]), res: h_res, ..Default::default() });
            let st = idx(rw, dst_strides[i]);
            let h_res = ty;
            v = Cast::make(rw, op, &llvm::InsertValueOp { container: v, value: st, position: positions(ctx, &[4, i as i64]), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 同 MLIR `computeContiguousStrides`：最内维步长为 1，且（非恒等布局时）静态地按行主序连续
fn contiguous_strides(lay: &Layout) -> Option<Vec<Option<i64>>> {
    if lay.strides.last().is_some_and(|s| *s != Some(1)) {
        return None;
    }
    if lay.identity {
        return Some(lay.strides.clone());
    }
    for i in 0..lay.strides.len().saturating_sub(1) {
        let (Some(n), Some(s), Some(s1)) = (lay.sizes[i + 1], lay.strides[i], lay.strides[i + 1]) else { return None };
        if s != s1 * n {
            return None;
        }
    }
    Some(lay.strides.clone())
}

/// 可伸缩一维 `vector.create_mask` → `step_vector` 与上界比较；`force_32bit` 时下标用 i32
struct CreateMask {
    force_32bit: bool,
}
impl<'a> Rule<'a> for CreateMask {
    type Root = vector::CreateMaskOp;
    fn rewrite(&self, r: &vector::CreateMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use mlirformat::dialects::arith;
        let Some((dims, scalable)) = vshape(ctx, r.result) else { return false };
        if dims.len() != 1 || !scalable || r.mask_dim_sizes.len() != 1 {
            return false;
        }
        let bits = if self.force_32bit { 32 } else { 64 };
        let idx_ty = ctx.int(bits);
        let vty = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("vector<[{}]x{idx_ty}>", dims[0], idx_ty = Printer::type_text(ctx, idx_ty)));
        let h_res = vty;
        let indices = Cast::make(rw, op, &llvm::StepVectorOp { res: h_res, ..Default::default() });
        // 同 MLIR：这条规则没有类型转换器，适配器给的是原值（`index`）
        let mut bound = r.mask_dim_sizes[0];
        let bound_ty_id = rw.ssa().value(bound).ty();
        let bound_ty = rw.ty_of(bound);
        if self.force_32bit {
            let max = Cast::make(rw, op, &arith::Constant { value: ctx.attr(AttrData::int(2147483647, Some(Ty::INDEX))), result: Ty::INDEX, ..Default::default() });
            bound = Cast::make(rw, op, &arith::MinSI { lhs: bound, rhs: max, result: bound_ty_id, ..Default::default() });
        }
        // `getValueOrCreateCastToIndexLike`：类型不同时 `arith.index_cast`
        if bound_ty != idx_ty {
            let h = idx_ty;
            bound = Cast::make(rw, op, &arith::IndexCast { input: bound, out: h, ..Default::default() });
        }
        let bounds = Cast::make(rw, op, &vector::BroadcastOp { source: bound, vector: vty, ..Default::default() });
        let i1v = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("vector<[{}]xi1>", dims[0]));
        let h = i1v;
        Cast::replace_with(rw, op, &arith::CmpI { predicate: arith::CmpIPredicate::slt, lhs: indices, rhs: bounds, result: h, ..Default::default() })
    }
}

struct Load(LlvmTypes, VectorToLlvmOptions);
impl<'a> Rule<'a> for Load {
    type Root = vector::LoadOp;
    fn rewrite(&self, r: &vector::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        if rank(ctx, r.result).is_none_or(|n| n > 1) {
            return false;
        }
        let mty = rw.ssa().value(r.base).ty();
        let Some(align) = alignment(ctx, t, &r.alignment, r.result, mty, self.1.use_vector_alignment) else { return false };
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let nw = if self.1.enable_gep_inbounds_nuw { 7 } else { 0 };
        let vty = t.convert(ctx, r.result);
        let base = Cast::operand(rw, t, r.base, op);
        let idx: Vec<ValueId> = r.indices.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let p = strided_ptr(rw, t, &lay, base, &idx, nw, op);
        let nontemporal = matches!(r.nontemporal.map(|x| ctx.attr_data(x)), Some(AttrData::Bool(true)));
        let h_res = vty;
        Cast::replace_with(rw, op, &llvm::LoadOp { addr: p, alignment: Some(ctx.attr(AttrData::int(i128::from(align as i64), Some(Ty::I64)))), nontemporal, res: h_res, ..Default::default() })
    }
}

struct Store(LlvmTypes, VectorToLlvmOptions);
impl<'a> Rule<'a> for Store {
    type Root = vector::StoreOp;
    fn rewrite(&self, r: &vector::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let vty = rw.ssa().value(r.value_to_store).ty();
        if rank(ctx, vty).is_none_or(|n| n > 1) {
            return false;
        }
        let mty = rw.ssa().value(r.base).ty();
        let Some(align) = alignment(ctx, t, &r.alignment, vty, mty, self.1.use_vector_alignment) else { return false };
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let nw = if self.1.enable_gep_inbounds_nuw { 7 } else { 0 };
        let value = Cast::operand(rw, t, r.value_to_store, op);
        let base = Cast::operand(rw, t, r.base, op);
        let idx: Vec<ValueId> = r.indices.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let p = strided_ptr(rw, t, &lay, base, &idx, nw, op);
        let nontemporal = matches!(r.nontemporal.map(|x| ctx.attr_data(x)), Some(AttrData::Bool(true)));
        rw.create(&llvm::StoreOp { value, addr: p, alignment: Some(ctx.attr(AttrData::int(i128::from(align as i64), Some(Ty::I64)))), nontemporal, ..Default::default() }, op);
        rw.replace(op, &[]);
        true
    }
}

struct MaskedLoad(LlvmTypes, VectorToLlvmOptions);
impl<'a> Rule<'a> for MaskedLoad {
    type Root = vector::MaskedLoadOp;
    fn rewrite(&self, r: &vector::MaskedLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        if rank(ctx, r.result).is_none_or(|n| n > 1) {
            return false;
        }
        let mty = rw.ssa().value(r.base).ty();
        let Some(align) = alignment(ctx, t, &r.alignment, r.result, mty, self.1.use_vector_alignment) else { return false };
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let vty = t.convert(ctx, r.result);
        let base = Cast::operand(rw, t, r.base, op);
        let idx: Vec<ValueId> = r.indices.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let mask = Cast::operand(rw, t, r.mask, op);
        let pass = Cast::operand(rw, t, r.pass_thru, op);
        let p = strided_ptr(rw, t, &lay, base, &idx, 0, op);
        let h_res = vty;
        Cast::replace_with(rw, op, &llvm::MaskedLoadOp { data: p, mask, pass_thru: alloc::vec![pass], alignment: ctx.attr(AttrData::int(i128::from(align as i64), Some(Ty::I32))), res: h_res, ..Default::default() })
    }
}

struct MaskedStore(LlvmTypes, VectorToLlvmOptions);
impl<'a> Rule<'a> for MaskedStore {
    type Root = vector::MaskedStoreOp;
    fn rewrite(&self, r: &vector::MaskedStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let vty = rw.ssa().value(r.value_to_store).ty();
        if rank(ctx, vty).is_none_or(|n| n > 1) {
            return false;
        }
        let mty = rw.ssa().value(r.base).ty();
        let Some(align) = alignment(ctx, t, &r.alignment, vty, mty, self.1.use_vector_alignment) else { return false };
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let base = Cast::operand(rw, t, r.base, op);
        let idx: Vec<ValueId> = r.indices.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let mask = Cast::operand(rw, t, r.mask, op);
        let value = Cast::operand(rw, t, r.value_to_store, op);
        let p = strided_ptr(rw, t, &lay, base, &idx, 0, op);
        rw.create(&llvm::MaskedStoreOp { value, data: p, mask, alignment: ctx.attr(AttrData::int(i128::from(align as i64), Some(Ty::I32))), ..Default::default() }, op);
        rw.replace(op, &[]);
        true
    }
}

/// `ptr + index 向量` 的指针向量（同 MLIR `getIndexedPtrs`）
fn indexed_ptrs(rw: &mut Rewriter<'_, '_>, lay: &Layout, base: ValueId, index: ValueId, vty: Ty, op: OpId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let (dims, scalable) = vshape(ctx, vty)?;
    if dims.len() != 1 {
        return None;
    }
    let n = if scalable { alloc::format!("[{}]", dims[0]) } else { alloc::format!("{}", dims[0]) };
    let ptrs = mlirformat::Cursor::fixed_type(ctx, &alloc::format!("vector<{n}x{}>", Printer::type_text(ctx, lay.ptr)));
    Some(gep(rw, base, index, &lay.elem, &ptrs, 0, op))
}

struct Gather(LlvmTypes, VectorToLlvmOptions);
impl<'a> Rule<'a> for Gather {
    type Root = vector::GatherOp;
    fn rewrite(&self, r: &vector::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let mty = rw.ssa().value(r.base).ty();
        let Some(lay) = memref_layout(ctx, t, mty) else { return false };
        if rank(ctx, r.result) != Some(1) {
            return false;
        }
        let Some(align) = alignment(ctx, t, &r.alignment, r.result, mty, self.1.use_vector_alignment) else { return false };
        let base = Cast::operand(rw, t, r.base, op);
        let offs: Vec<ValueId> = r.offsets.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let indices = Cast::operand(rw, t, r.indices, op);
        let mask = Cast::operand(rw, t, r.mask, op);
        let pass = Cast::operand(rw, t, r.pass_thru, op);
        let p = strided_ptr(rw, t, &lay, base, &offs, 0, op);
        let res_ty = r.result.clone();
        let Some(ptrs) = indexed_ptrs(rw, &lay, p, indices, res_ty, op) else { return false };
        let gathered = t.convert(ctx, r.result);
        let h_res = gathered;
        Cast::replace_with(rw, op, &llvm::MaskedGatherOp { ptrs, mask, pass_thru: alloc::vec![pass], alignment: ctx.attr(AttrData::int(i128::from(align as i64), Some(Ty::I32))), res: h_res, ..Default::default() })
    }
}

struct Scatter(LlvmTypes, VectorToLlvmOptions);
impl<'a> Rule<'a> for Scatter {
    type Root = vector::ScatterOp;
    fn rewrite(&self, r: &vector::ScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let mty = rw.ssa().value(r.base).ty();
        let Some(lay) = memref_layout(ctx, t, mty) else { return false };
        let vty = rw.ty_of(r.value_to_store);
        if rank(ctx, vty) != Some(1) {
            return false;
        }
        let Some(align) = alignment(ctx, t, &r.alignment, vty, mty, self.1.use_vector_alignment) else { return false };
        let base = Cast::operand(rw, t, r.base, op);
        let offs: Vec<ValueId> = r.offsets.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let indices = Cast::operand(rw, t, r.indices, op);
        let mask = Cast::operand(rw, t, r.mask, op);
        let value = Cast::operand(rw, t, r.value_to_store, op);
        let p = strided_ptr(rw, t, &lay, base, &offs, 0, op);
        let Some(ptrs) = indexed_ptrs(rw, &lay, p, indices, vty, op) else { return false };
        rw.create(&llvm::MaskedScatterOp { value, ptrs, mask, alignment: ctx.attr(AttrData::int(i128::from(align as i64), Some(Ty::I32))), ..Default::default() }, op);
        rw.replace(op, &[]);
        true
    }
}

/// 参数属性 `[{llvm.align = N : i64}, {}, {}]`（同 MLIR 的 `masked_expandload` / `masked_compressstore` 构造器：对齐挂在指针参数上）
fn ptr_align_attrs(ctx: &Context, align: i64, ptr_pos: usize, n: usize) -> Option<Attr> {
    // 对齐缺省就是 1，不写（同 MLIR `getLLVMAlignParamForCompressExpand`）
    if align == 1 {
        return None;
    }
    let dicts = (0..n)
        .map(|i| {
            if i == ptr_pos {
                AttrData::Dict((alloc::vec![(ctx.sym("llvm.align"), ctx.attr(AttrData::int(i128::from(align), Some(Ty::I64))))]).into())
            } else {
                AttrData::Dict(Vec::new().into())
            }
        })
        .map(|a| ctx.attr(a)).collect();
    Some(ctx.attr(AttrData::Array(dicts)))
}

struct ExpandLoad(LlvmTypes);
impl<'a> Rule<'a> for ExpandLoad {
    type Root = vector::ExpandLoadOp;
    fn rewrite(&self, r: &vector::ExpandLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let mty = rw.ssa().value(r.base).ty();
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let vty = t.convert(ctx, r.result);
        let base = Cast::operand(rw, t, r.base, op);
        let idx: Vec<ValueId> = r.indices.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let mask = Cast::operand(rw, t, r.mask, op);
        let passthru = Cast::operand(rw, t, r.pass_thru, op);
        let p = strided_ptr(rw, t, &lay, base, &idx, 0, op);
        let align = explicit_align(ctx, &r.alignment).unwrap_or(1);
        let h_res = vty;
        Cast::replace_with(rw, op, &llvm::MaskedExpandLoadOp { ptr: p, mask, passthru, arg_attrs: ptr_align_attrs(ctx, align, 0, 3), res: h_res, ..Default::default() })
    }
}

struct CompressStore(LlvmTypes);
impl<'a> Rule<'a> for CompressStore {
    type Root = vector::CompressStoreOp;
    fn rewrite(&self, r: &vector::CompressStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let mty = rw.ssa().value(r.base).ty();
        let Some(lay) = Layout::of(ctx, t, mty) else { return false };
        let base = Cast::operand(rw, t, r.base, op);
        let idx: Vec<ValueId> = r.indices.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
        let mask = Cast::operand(rw, t, r.mask, op);
        let value = Cast::operand(rw, t, r.value_to_store, op);
        let p = strided_ptr(rw, t, &lay, base, &idx, 0, op);
        let align = explicit_align(ctx, &r.alignment).unwrap_or(1);
        rw.create(&llvm::MaskedCompressStoreOp { value, ptr: p, mask, arg_attrs: ptr_align_attrs(ctx, align, 1, 3), ..Default::default() }, op);
        rw.replace(op, &[]);
        true
    }
}

fn explicit_align(ctx: &Context, a: &Option<Attr>) -> Option<i64> {
    match a.map(|x| ctx.attr_data(x)) {
        Some(a @ AttrData::Int { .. }) => a.as_i64(),
        _ => None,
    }
}

// ---------------------------------------------------------------- 归约

/// `#vector.kind<add>` 的名字
fn kind_name(ctx: &Context, a: Attr) -> String {
    match ctx.attr_data(a) {
        AttrData::Extended { ext, .. } => String::from(ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>').trim()),
        _ => String::new(),
    }
}

/// 快速数学标志转成 llvm 的（规范顺序由 `rename_flags` 定），`reassoc` 为真时再加上 `reassoc`
fn fmf(ctx: &Context, a: &Option<Attr>, reassoc: bool) -> Option<Attr> {
    if !reassoc {
        return rename_flags(ctx, a, "llvm.fastmath");
    }
    let body = match a.map(|x| ctx.attr_data(x)) {
        Some(AttrData::Extended { ext, .. }) => ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>').to_owned(),
        _ => String::new(),
    };
    let with = crate::consts::raw_attr(ctx, "arith.fastmath", &alloc::format!("<{body},reassoc>"));
    rename_flags(ctx, &Some(with), "llvm.fastmath")
}

/// 安静 NaN（正 / 负）的位模式
fn qnan(ty: Ty, neg: bool) -> &'static str {
    use mlircontext::FloatKind as F;
    match (ty, neg) {
        (TypeData::Float(F::F16), false) => "0x7E00",
        (TypeData::Float(F::F16), true) => "0xFE00",
        (TypeData::Float(F::BF16), false) => "0x7FC0",
        (TypeData::Float(F::BF16), true) => "0xFFC0",
        (TypeData::Float(F::F64), false) => "0x7FF8000000000000",
        (TypeData::Float(F::F64), true) => "0xFFF8000000000000",
        (_, false) => "0x7FC00000",
        (_, true) => "0xFFC00000",
    }
}

/// 归约的中性值
#[derive(Clone, Copy)]
enum Neutral {
    Zero,
    IntOne,
    FpOne,
    AllOnes,
    SIntMin,
    UIntMin,
    SIntMax,
    UIntMax,
    FpMin,
    FpMax,
}

fn neutral(rw: &mut Rewriter<'_, '_>, ty: Ty, n: Neutral, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let bits = match ctx.ty_data(ty) {
        TypeData::Integer { width, .. } => width,
        _ => &ctx.bit_width(ty).unwrap_or(32),
    };
    let int = |rw: &mut Rewriter<'_, '_>, v: i128| int_const_wide(rw, ty, v, op);
    match n {
        Neutral::Zero if Shaped::int_width_of(ty, ctx).is_some() => int(rw, 0),
        Neutral::Zero => LlvmConst::new(rw, op).float(ctx, ty, "0.000000e+00"),
        Neutral::IntOne => int(rw, 1),
        Neutral::FpOne => LlvmConst::new(rw, op).float(ctx, ty, "1.000000e+00"),
        Neutral::AllOnes | Neutral::UIntMax => int(rw, -1),
        Neutral::SIntMin => int(rw, -(1i128 << (bits - 1))),
        Neutral::UIntMin => int(rw, 0),
        Neutral::SIntMax => int(rw, (1i128 << (bits - 1)) - 1),
        Neutral::FpMin => LlvmConst::new(rw, op).float(ctx, ty, qnan(ty, false)),
        Neutral::FpMax => LlvmConst::new(rw, op).float(ctx, ty, qnan(ty, true)),
    }
}

fn int_const_wide(rw: &mut Rewriter<'_, '_>, ty: Ty, v: i128, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let value = ctx.attr(AttrData::int(v as i128, Some(ty.clone())));
    Cast::make(rw, op, &llvm::ConstantOp { value, res: ty, ..Default::default() })
}

struct Reduction(LlvmTypes, bool);
impl<'a> Rule<'a> for Reduction {
    type Root = vector::ReductionOp;
    fn rewrite(&self, r: &vector::ReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use llvm::ICmpPredicate as P;
        let t = &self.0;
        let kind = kind_name(ctx, &r.kind);
        let res = t.convert(ctx, r.dest);
        let v = Cast::operand(rw, t, r.vector, op);
        let acc = r.acc.first().map(|&a| Cast::operand(rw, t, a, op));
        if Shaped::int_width_of(r.dest, ctx).is_some() {
            let arith = |rw: &mut Rewriter<'_, '_>, red: ValueId, mk: &dyn Fn(&mut Rewriter<'_, '_>, ValueId, ValueId) -> ValueId| match acc {
                Some(a) => mk(rw, a, red),
                None => red,
            };
            let cmp = |rw: &mut Rewriter<'_, '_>, red: ValueId, p: P| match acc {
                Some(a) => {
                    let c = Cast::make(rw, op, &llvm::ICmpOp { lhs: a, rhs: red, predicate: p, res: mlircontext::Ty::I1, ..Default::default() });
                    let h_res = res;
                    Cast::make(rw, op, &llvm::SelectOp { condition: c, true_value: a, false_value: red, res: h_res, ..Default::default() })
                }
                None => red,
            };
            let rt = res.clone();
            let out = match kind.as_str() {
                "add" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceAddOp { in_: v, res: h_res, ..Default::default() });
                    let h_res = rt;
                    arith(rw, red, &|rw, a, b| Cast::make(rw, op, &llvm::AddOp { lhs: a, rhs: b, res: h_res, ..Default::default() }))
                }
                "mul" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceMulOp { in_: v, res: h_res, ..Default::default() });
                    let h_res = rt;
                    arith(rw, red, &|rw, a, b| Cast::make(rw, op, &llvm::MulOp { lhs: a, rhs: b, res: h_res, ..Default::default() }))
                }
                "minui" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceUMinOp { in_: v, res: h_res, ..Default::default() });
                    cmp(rw, red, P::Ule)
                }
                "minsi" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceSMinOp { in_: v, res: h_res, ..Default::default() });
                    cmp(rw, red, P::Sle)
                }
                "maxui" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceUMaxOp { in_: v, res: h_res, ..Default::default() });
                    cmp(rw, red, P::Uge)
                }
                "maxsi" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceSMaxOp { in_: v, res: h_res, ..Default::default() });
                    cmp(rw, red, P::Sge)
                }
                "and" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceAndOp { in_: v, res: h_res, ..Default::default() });
                    let h_res = rt;
                    arith(rw, red, &|rw, a, b| Cast::make(rw, op, &llvm::AndOp { lhs: a, rhs: b, res: h_res, ..Default::default() }))
                }
                "or" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceOrOp { in_: v, res: h_res, ..Default::default() });
                    let h_res = rt;
                    arith(rw, red, &|rw, a, b| Cast::make(rw, op, &llvm::OrOp { lhs: a, rhs: b, res: h_res, ..Default::default() }))
                }
                "xor" => {
                    let h_res = rt;
                    let red = Cast::make(rw, op, &llvm::VectorReduceXorOp { in_: v, res: h_res, ..Default::default() });
                    let h_res = rt;
                    arith(rw, red, &|rw, a, b| Cast::make(rw, op, &llvm::XOrOp { lhs: a, rhs: b, res: h_res, ..Default::default() }))
                }
                _ => return false,
            };
            Cast::replace(rw, op, &[out]);
            return true;
        }
        if !matches!(ctx.ty_data(r.dest), TypeData::Float(_)) {
            return false;
        }
        let fm = fmf(&r.fastmath, self.1);
        let out = match kind.as_str() {
            "add" => {
                let start = acc.unwrap_or_else(|| neutral(rw, res, Neutral::Zero, op));
                let h_res = res;
                Cast::make(rw, op, &llvm::VectorReduceFAddOp { start_value: start, input: v, fastmath_flags: fm, res: h_res, ..Default::default() })
            }
            "mul" => {
                let start = acc.unwrap_or_else(|| neutral(rw, res, Neutral::FpOne, op));
                let h_res = res;
                Cast::make(rw, op, &llvm::VectorReduceFMulOp { start_value: start, input: v, fastmath_flags: fm, res: h_res, ..Default::default() })
            }
            "minimumf" => {
                let h_res = res;
                let red = Cast::make(rw, op, &llvm::VectorReduceFMinimumOp { in_: v, fastmath_flags: fm, res: h_res, ..Default::default() });
                fp_cmp_acc(rw, &kind, red, acc, res, op)
            }
            "maximumf" => {
                let h_res = res;
                let red = Cast::make(rw, op, &llvm::VectorReduceFMaximumOp { in_: v, fastmath_flags: fm, res: h_res, ..Default::default() });
                fp_cmp_acc(rw, &kind, red, acc, res, op)
            }
            "minnumf" => {
                let h_res = res;
                let red = Cast::make(rw, op, &llvm::VectorReduceFMinOp { in_: v, fastmath_flags: fm, res: h_res, ..Default::default() });
                fp_cmp_acc(rw, &kind, red, acc, res, op)
            }
            "maxnumf" => {
                let h_res = res;
                let red = Cast::make(rw, op, &llvm::VectorReduceFMaxOp { in_: v, fastmath_flags: fm, res: h_res, ..Default::default() });
                fp_cmp_acc(rw, &kind, red, acc, res, op)
            }
            _ => return false,
        };
        Cast::replace(rw, op, &[out]);
        true
    }
}

/// 有累加值时与归约结果再比一次（同 MLIR `VectorToScalarMapper`：maximum / minimum / maxnum / minnum，不带快速数学标志）
fn fp_cmp_acc(rw: &mut Rewriter<'_, '_>, kind: &str, red: ValueId, acc: Option<ValueId>, res: Ty, op: OpId) -> ValueId {
    let Some(a) = acc else { return red };
    let res = res.clone();
    match kind {
        "minimumf" => {
            let h_res = res;
            Cast::make(rw, op, &llvm::MinimumOp { a: red, b: a, res: h_res, ..Default::default() })
        }
        "maximumf" => {
            let h_res = res;
            Cast::make(rw, op, &llvm::MaximumOp { a: red, b: a, res: h_res, ..Default::default() })
        }
        "minnumf" => {
            let h_res = res;
            Cast::make(rw, op, &llvm::MinNumOp { a: red, b: a, res: h_res, ..Default::default() })
        }
        _ => {
            let h_res = res;
            Cast::make(rw, op, &llvm::MaxNumOp { a: red, b: a, res: h_res, ..Default::default() })
        }
    }
}

/// `vector.mask` 包着的 `vector.reduction` → `llvm.intr.vp.reduce.*`（同 MLIR `MaskedReductionOpConversion`）
struct MaskedReduction(LlvmTypes);
impl<'a> Rule<'a> for MaskedReduction {
    type Root = vector::MaskOp;
    fn rewrite(&self, r: &vector::MaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = &self.0;
        let Some(&blk) = rw.ssa().region(r.mask_region).blocks().first() else { return false };
        let Some(inner) = rw.ssa().block(blk).ops().next() else { return false };
        let Some(red) = rw.ssa().op(inner).get::<vector::ReductionOp>() else { return false };
        let kind = kind_name(ctx, &red.kind);
        let res = t.convert(ctx, red.dest);
        // 同 MLIR：用被包的 op 原来的操作数（不经适配器）
        let v = red.vector;
        let acc = red.acc.first().copied();
        let mask = r.mask;
        let vty_id = rw.ssa().value(v).ty();
        let vty = rw.ssa().value(v).ty().clone();
        let int = Shaped::int_width_of(red.dest, ctx).is_some();
        let fm = fmf(&red.fastmath, false);
        let out = match kind.as_str() {
            "maximumf" | "minimumf" => {
                // 被掩掉的位置换成中性值：maximum 用最小的负数（-次正规最小值），minimum 用最大的有限值；写法同上游打印（6 位有效数字）
                let lit = match (kind.as_str(), ctx.bit_width(red.dest).unwrap_or(32)) {
                    ("maximumf", 64) => "-4.940660e-324",
                    ("maximumf", 16) => "-5.960460e-08",
                    ("maximumf", _) => "-1.401300e-45",
                    (_, 64) => "1.7976931348623157E+308",
                    (_, 16) => "6.550400e+04",
                    _ => "3.40282347E+38",
                };
                let value = AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<{lit}>")), ty: Some(vty.clone()) };
                let n = Cast::make(rw, op, &llvm::ConstantOp { value: ctx.attr(value), res: vty_id, ..Default::default() });
                let sel = Cast::make(rw, op, &llvm::SelectOp { condition: mask, true_value: v, false_value: n, res: vty_id, ..Default::default() });
                let red_v = if kind == "maximumf" {
                    let h_res = res;
                    Cast::make(rw, op, &llvm::VectorReduceFMaximumOp { in_: sel, fastmath_flags: fm, res: h_res, ..Default::default() })
                } else {
                    let h_res = res;
                    Cast::make(rw, op, &llvm::VectorReduceFMinimumOp { in_: sel, fastmath_flags: fm, res: h_res, ..Default::default() })
                };
                fp_cmp_acc(rw, &kind, red_v, acc, res, op)
            }
            _ => {
                let n = match (kind.as_str(), int) {
                    ("add", _) => Neutral::Zero,
                    ("mul", true) => Neutral::IntOne,
                    ("mul", false) => Neutral::FpOne,
                    ("minui", _) => Neutral::UIntMax,
                    ("minsi", _) => Neutral::SIntMax,
                    ("maxui", _) => Neutral::UIntMin,
                    ("maxsi", _) => Neutral::SIntMin,
                    ("and", _) => Neutral::AllOnes,
                    ("or" | "xor", _) => Neutral::Zero,
                    ("minnumf", _) => Neutral::FpMax,
                    ("maxnumf", _) => Neutral::FpMin,
                    _ => return false,
                };
                let start = match acc {
                    Some(a) => a,
                    None => neutral(rw, res, n, op),
                };
                // 向量长度（同 MLIR `createVectorLengthValue`）
                let Some((dims, scalable)) = vshape(ctx, vty) else { return false };
                let mut evl = LlvmConst::new(rw, op).int(ctx, Ty::I32, dims[0]);
                if scalable {
                    use mlirformat::dialects::arith;
                    let vs = Cast::make(rw, op, &vector::VectorScaleOp { res: Ty::INDEX, ..Default::default() });
                    let vs = Cast::make(rw, op, &arith::IndexCast { input: vs, out: Ty::I32, ..Default::default() });
                    evl = Cast::make(rw, op, &arith::MulI { lhs: evl, rhs: vs, overflow_flags: IntegerOverflowFlags::none, result: Ty::I32, ..Default::default() });
                }
                let res = res.clone();
                vp_reduce(rw, &kind, int, start, v, mask, evl, res, op)
            }
        };
        Cast::replace(rw, op, &[out]);
        true
    }
}

/// 按归约种类建 `llvm.intr.vp.reduce.*`
#[allow(clippy::too_many_arguments)]
fn vp_reduce(rw: &mut Rewriter<'_, '_>, kind: &str, int: bool, s: ValueId, val: ValueId, mask: ValueId, evl: ValueId, res: Ty, op: OpId) -> ValueId {
    match (kind, int) {
        ("add", true) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceAddOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("add", false) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceFAddOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("mul", true) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceMulOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("mul", false) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceFMulOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("minui", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceUMinOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("minsi", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceSMinOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("maxui", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceUMaxOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("maxsi", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceSMaxOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("and", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceAndOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("or", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceOrOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("xor", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceXorOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        ("minnumf", _) => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceFMinOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
        _ => {
            let h_res = res;
            Cast::make(rw, op, &llvm::VPReduceFMaxOp { satrt_value: s, val, mask, evl, res: h_res, ..Default::default() })
        }
    }
}
