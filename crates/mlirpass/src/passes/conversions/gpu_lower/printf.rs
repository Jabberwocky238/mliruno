//! `gpu.printf`（上游 `GPUPrintfOpToHIPLowering` / `GPUPrintfOpToLLVMCallLowering`）。
//!
//! 格式串存成模块里的 `llvm.mlir.global internal constant @printfFormat_N("..\00")`（内容相同的复用）。
//! - HIP：`__ockl_printf_begin(0)`，`__ockl_printf_append_string_n(desc, 串, 长度, 是否最后)`，参数每 7 个一组调
//!   `__ockl_printf_append_args`（浮点扩到 f64 再 bitcast 成 i64，其余 zext 到 i64，不足补 0）；
//! - OpenCL：格式串在地址空间 4，直接 `llvm.call @printf(串, 参数..)`（变参）；
//! - 未指定运行时：不转。

use mlircontext::TypeTrait;
use crate::consts::CtxBuild;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, TypeData, FloatKind, OpId, Ty, ValueId, Context};
use mlirformat::dialects::{gpu, llvm};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Cursor;

use crate::passes::conversions::{Build, LlvmTypes};
use super::Vendor;
use crate::PassCx;

/// `runtime` 选项
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Runtime {
    #[default]
    Unknown,
    Hip,
    OpenCl,
}

const ARGS_PER_APPEND: usize = 7;

fn i(ctx: &Context, bits: u32) -> Ty {
    ctx.int(bits)
}

struct Module {
    top: mlircontext::BlockId,
    names: Vec<String>,
    /// 已有字符串常量：（名字，内容，地址空间）
    strings: Vec<(String, String, u32)>,
}

impl Module {
    fn new(ssa: &StaticSingleAssignment<'_>, m: OpId) -> Option<Self> {
        let ctx = ssa.ctx();
        let &r = ssa.op(m).regions().first()?;
        let &top = ssa.region(r).blocks().first()?;
        let mut names = Vec::new();
        let mut strings = Vec::new();
        for o in ssa.block(top).ops() {
            if let Some(g) = ssa.op(o).get::<llvm::GlobalOp>() {
                names.push(g.sym_name.clone());
                if let (true, Some(AttrData::Str { text: lit, .. })) = (g.constant, g.value.map(|x| ctx.attr_data(x))) {
                    let space = g.addr_space.as_ref().and_then(|a| ctx.attr_data(*a).as_i64()).map_or(0, |v| v as u32);
                    strings.push((g.sym_name.clone(), String::from(ctx.sym_str(*lit)), space));
                }
            } else if let Some(f) = ssa.op(o).get::<llvm::LLVMFuncOp>()
                && let AttrData::Str { text: lit, .. } = ctx.attr_data(f.sym_name)
            {
                names.push(String::from(ctx.sym_str(*lit)));
            }
        }
        Some(Self { top, names, strings })
    }

    /// 没有就在模块开头声明 `name`
    fn declare(&mut self, b: &mut Build<'_, '_>, name: &str, fty: Ty) {
        let ctx = &b.ssa.ctx().clone();
        if self.names.iter().any(|n| n == name) {
            return;
        }
        self.names.push(String::from(name));
        b.op(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(&name), function_type: ctx.attr(AttrData::Type(fty)), ..Default::default() }, At::Start(self.top));
    }

    /// 以 `\0` 结尾的字符串常量（上游 `getOrCreateStringConstant`），返回名字与字节数
    fn string(&mut self, b: &mut Build<'_, '_>, text: &str, space: u32) -> (String, usize) {
        let ctx = &b.ssa.ctx().clone();
        let mut s = String::from(text);
        s.push('\0');
        let n = byte_len(&s);
        if let Some((name, _, _)) = self.strings.iter().find(|(_, t, sp)| *t == s && *sp == space) {
            return (name.clone(), n);
        }
        let mut k = 0;
        let name = loop {
            let c = format!("printfFormat_{k}");
            if !self.names.contains(&c) {
                break c;
            }
            k += 1;
        };
        let linkage = mlirformat::Linkage::Internal;
        b.op(
            &llvm::GlobalOp {
                global_type: Cursor::fixed_type(ctx, &format!("!llvm.array<{n} x i8>")),
                constant: true,
                sym_name: name.clone(),
                linkage,
                value: Some(ctx.str_attr(&s.clone())),
                addr_space: (space != 0).then(|| ctx.attr(AttrData::int(i64::from(space).into(), Some(i(ctx, 32))))),
                ..Default::default()
            },
            At::Start(self.top),
        );
        self.names.push(name.clone());
        self.strings.push((name.clone(), s, space));
        (name, n)
    }
}

fn call(b: &mut Build<'_, '_>, name: &str, args: Vec<ValueId>, ret: Ty, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    b.value(&llvm::CallOp { callee: Some(ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into()))), callee_operands: args, result: (&vec![ret]).iter().map(|t| t).copied().collect(), ..Default::default() }, at)
}

fn constant(b: &mut Build<'_, '_>, v: i64, bits: u32, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(v.into(), Some(i(ctx, bits)))), res: i(ctx, bits), ..Default::default() }, at)
}

pub(super) fn lower(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, m: OpId, t: &LlvmTypes, runtime: Runtime, v: Vendor) {
    let ctx = cx.ctx();
    let nvvm = matches!(v, Vendor::Nvvm);
    if runtime == Runtime::Unknown && !nvvm {
        return;
    }
    let ops: Vec<OpId> = ssa.op(m).preorder().filter(|&o| ssa.op(o).is::<gpu::PrintfOp>()).collect();
    if ops.is_empty() {
        return;
    }
    // 全局与声明放进 printf 所在的最近一层符号表（gpu.module 或嵌在里面的 builtin.module）
    let table = |ssa: &StaticSingleAssignment<'_>, o: OpId| ssa.op(o).ancestors().find(|&a| a == m || ssa.op(a).is::<gpu::GPUModuleOp>() || ssa.op(a).is::<mlirformat::dialects::builtin::ModuleOp>()).unwrap_or(m);
    let mut tables: Vec<(OpId, Module)> = Vec::new();
    for &o in &ops {
        let tab = table(ssa, o);
        if !tables.iter().any(|(x, _)| *x == tab)
            && let Some(md) = Module::new(ssa, tab)
        {
            tables.push((tab, md));
        }
    }
    let mut b = Build::new(ssa, cx.dialects());
    for o in ops {
        let tab = table(b.ssa, o);
        let Some(md) = tables.iter_mut().find(|(x, _)| *x == tab).map(|(_, md)| md) else { continue };
        let p = b.ssa.op(o).get::<gpu::PrintfOp>().expect("上面筛过").clone();
        let AttrData::Str { text: lit, .. } = ctx.attr_data(p.format) else { continue };
        let text = String::from(ctx.sym_str(*lit));
        let at = At::Before(o);
        match runtime {
            _ if nvvm => vprintf(&mut b, md, t, &text, &p.args, at),
            Runtime::OpenCl => {
                let ptr = t.ptr_in(ctx, 4);
                let fty = Cursor::fixed_type(ctx, "!llvm.func<i32 (ptr<4>, ...)>");
                md.declare(&mut b, "printf", fty.clone());
                let (name, n) = md.string(&mut b, &text, 4);
                let h_res = ptr;
                let addr = b.value(&llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into())), res: h_res, ..Default::default() }, at);
                let start = gep0(&mut b, addr, n, ptr, at);
                let mut args = vec![start];
                args.extend(p.args.iter().copied());
                b.op(
                    &llvm::CallOp {
                        callee: Some(ctx.attr(AttrData::SymbolRef((vec![ctx.sym("printf")]).into()))),
                        callee_operands: args,
                        var_callee_type: Some(ctx.attr(AttrData::Type(fty))),
                        result: vec![i(ctx, 32)],
                        ..Default::default()
                    },
                    at,
                );
            }
            _ => {
                let i64t = i(ctx, 64);
                let i32t = i(ctx, 32);
                md.declare(&mut b, "__ockl_printf_begin", t.func_type(ctx, &[i64t.clone()], &[i64t.clone()]));
                if !p.args.is_empty() {
                    let mut ins = vec![i64t.clone(), i32t.clone()];
                    ins.extend(core::iter::repeat_n(i64t.clone(), ARGS_PER_APPEND));
                    ins.push(i32t.clone());
                    md.declare(&mut b, "__ockl_printf_append_args", t.func_type(ctx, &ins, &[i64t.clone()]));
                }
                md.declare(&mut b, "__ockl_printf_append_string_n", t.func_type(ctx, &[i64t.clone(), t.ptr(ctx), i64t.clone(), i32t.clone()], &[i64t.clone()]));
                let zero64 = constant(&mut b, 0, 64, at);
                let mut desc = call(&mut b, "__ockl_printf_begin", vec![zero64], i64t.clone(), at);
                let (name, n) = md.string(&mut b, &text, 0);
                let h_res = t.ptr(ctx);
                let addr = b.value(&llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into())), res: h_res, ..Default::default() }, at);
                let start = gep0(&mut b, addr, n, t.ptr(ctx), at);
                let len = constant(&mut b, n as i64, 64, at);
                let one = constant(&mut b, 1, 32, at);
                let zero = constant(&mut b, 0, 32, at);
                let last = if p.args.is_empty() { one } else { zero };
                desc = call(&mut b, "__ockl_printf_append_string_n", vec![desc, start, len, last], i64t.clone(), at);
                for (g, chunk) in p.args.chunks(ARGS_PER_APPEND).enumerate() {
                    let count = constant(&mut b, chunk.len() as i64, 32, at);
                    let mut args = vec![desc, count];
                    for &a in chunk {
                        let ty = b.ty(a);
                        let mut v = a;
                        if let TypeData::Float(k) = ctx.ty_data(ty) {
                            if *k != FloatKind::F64 {
                                v = b.value(&llvm::FPExtOp { arg: v, res: mlircontext::Ty::F64, ..Default::default() }, at);
                            }
                            v = b.value(&llvm::BitcastOp { arg: v, res: i64t, ..Default::default() }, at);
                        } else if !matches!(ctx.ty_data(ty), TypeData::Integer { width: 64, .. }) {
                            v = b.value(&llvm::ZExtOp { arg: v, res: i64t, ..Default::default() }, at);
                        }
                        args.push(v);
                    }
                    args.extend(core::iter::repeat_n(zero64, ARGS_PER_APPEND - chunk.len()));
                    let is_last = (g + 1) * ARGS_PER_APPEND >= p.args.len();
                    args.push(if is_last { one } else { zero });
                    desc = call(&mut b, "__ockl_printf_append_args", args, i64t.clone(), at);
                }
            }
        }
        b.ssa.op_mut(o).erase();
    }
}

/// nvvm：`vprintf(格式串, 参数块)`（上游 `GPUPrintfOpToVPrintfLowering`）：浮点参数提升到 f64，参数依次存进栈上的
/// 结构体，传其地址
fn vprintf(b: &mut Build<'_, '_>, md: &mut Module, t: &LlvmTypes, text: &str, args: &[ValueId], at: At) {
    let ctx = &b.ssa.ctx().clone();
    let ptr = t.ptr(ctx);
    md.declare(b, "vprintf", t.func_type(ctx, &[ptr.clone(), ptr.clone()], &[i(ctx, 32)]));
    let (name, n) = md.string(b, text, 0);
    let h_res = ptr;
    let addr = b.value(&llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into())), res: h_res, ..Default::default() }, at);
    let start = gep0(b, addr, n, ptr.clone(), at);
    let mut vals = Vec::new();
    for &a in args {
        let v = match ctx.ty_data(b.ty(a)) {
            &TypeData::Float(mlircontext::FloatKind::F64) => a,
            TypeData::Float(_) => b.value(&llvm::FPExtOp { arg: a, res: mlircontext::Ty::F64, ..Default::default() }, at),
            _ => a,
        };
        vals.push(v);
    }
    let st = llvm::LlvmStruct { fields: Some(vals.iter().map(|&v| b.ty(v)).collect()), ..Default::default() }.ty(ctx);
    let h_res = i(ctx, 64);
    let one = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(1, Some(Ty::INDEX))), res: h_res, ..Default::default() }, at);
    let h_res = ptr;
    let buf = b.value(&llvm::AllocaOp { array_size: one, elem_type: ctx.attr(AttrData::Type(st.clone())), res: h_res, ..Default::default() }, at);
    for (k, &v) in vals.iter().enumerate() {
        let idx = AttrData::DenseArray { elem: i(ctx, 32), values: vec![0, k as i64].into() };
        let h_res = ptr;
        let p = b.value(&llvm::GEPOp { base: buf, raw_constant_indices: ctx.attr(idx), elem_type: ctx.attr(AttrData::Type(st.clone())), res: h_res, ..Default::default() }, at);
        b.op(&llvm::StoreOp { value: v, addr: p, ..Default::default() }, at);
    }
    call(b, "vprintf", vec![start, buf], i(ctx, 32), at);
}

/// 字符串字面量原文（带 `\n`、`\0A` 一类转义）解码后的字节数
fn byte_len(s: &str) -> usize {
    let quoted = mlirformat::Printer::quoted(s);
    let b = &quoted.as_bytes()[1..quoted.len() - 1];
    let (mut i, mut n) = (0, 0);
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            i += if b.get(i + 1).is_some_and(u8::is_ascii_hexdigit) && b.get(i + 2).is_some_and(u8::is_ascii_hexdigit) { 3 } else { 2 };
        } else {
            i += 1;
        }
        n += 1;
    }
    n
}

/// `getelementptr base[0, 0]`（元素类型 `!llvm.array<n x i8>`）
fn gep0(b: &mut Build<'_, '_>, base: ValueId, n: usize, ptr: Ty, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let zero = AttrData::DenseArray { elem: i(ctx, 32), values: vec![0, 0].into() };
    let elem = Cursor::fixed_type(ctx, &format!("!llvm.array<{n} x i8>"));
    b.value(&llvm::GEPOp { base, raw_constant_indices: ctx.attr(zero), elem_type: ctx.attr(AttrData::Type(elem)), res: ptr, ..Default::default() }, at)
}
