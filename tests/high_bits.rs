//! 窄整数在寄存器里的高位不定义（aarch64、x86）或按符号扩展存放（riscv）：选指令处处要按值的位宽算，不能看整个寄存器。
//! 逐个算子把 `i64` 实参截成窄整数再算（或直接收窄整数的实参：SysV x86-64 与 AAPCS64 都不规定没写 `zeroext` / `signext` 的窄实参
//! 与返回值的高位），高位给几种不同的内容，结果必须一样。装进 JIT 在本机真跑。
#![cfg(any(all(feature = "dialect-x86", target_arch = "x86_64"), all(feature = "dialect-aarch64", target_arch = "aarch64")))]
#![cfg_attr(miri, allow(unused))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::Dialects;
use mliruno::format::dialects::{builtin::BuiltinDialect, func::FuncDialect, llvm::LlvmDialect};
use mliruno::pass::{Behaviors, PassCx, PassManager};
use mliruno::target::{ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};

#[cfg(target_arch = "aarch64")]
use mliruno::{format::dialects::aarch64::Aarch64 as Isa, pass::{Aarch64RegAlloc as Alloc, LlvmToAarch64 as Select}, target::Aarch64 as Arch};
#[cfg(target_arch = "x86_64")]
use mliruno::{format::dialects::x86::X86 as Isa, pass::{LlvmToX86 as Select, X86RegAlloc as Alloc}, target::X86_64 as Arch};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

#[cfg(target_arch = "aarch64")]
fn arch() -> Arch {
    Arch::new()
}

#[cfg(target_arch = "x86_64")]
fn arch() -> Arch {
    Arch
}

/// 用 `%a`、`%b`（`T` 位宽）与 `%amt`（小于位宽）、`%div`（1..=8）算出 `%r`；第三项是 `%r` 的类型（`T` 同位宽）
const OPS: &[(&str, &str, &str)] = &[
    ("add", "%r = llvm.add %a, %b : T", "T"),
    ("sub", "%r = llvm.sub %a, %b : T", "T"),
    ("mul", "%r = llvm.mul %a, %b : T", "T"),
    ("and", "%r = llvm.and %a, %b : T", "T"),
    ("or", "%r = llvm.or %a, %b : T", "T"),
    ("xor", "%r = llvm.xor %a, %b : T", "T"),
    ("shl", "%r = llvm.shl %a, %amt : T", "T"),
    ("lshr", "%r = llvm.lshr %a, %amt : T", "T"),
    ("ashr", "%r = llvm.ashr %a, %amt : T", "T"),
    ("udiv", "%r = llvm.udiv %a, %div : T", "T"),
    ("urem", "%r = llvm.urem %a, %div : T", "T"),
    ("sdiv", "%r = llvm.sdiv %a, %div : T", "T"),
    ("srem", "%r = llvm.srem %a, %div : T", "T"),
    ("udiv 10", "%k = llvm.mlir.constant(10 : T) : T\n%r = llvm.udiv %a, %k : T", "T"),
    ("sdiv 10", "%k = llvm.mlir.constant(10 : T) : T\n%r = llvm.sdiv %a, %k : T", "T"),
    ("sdiv 8", "%k = llvm.mlir.constant(8 : T) : T\n%r = llvm.sdiv %a, %k : T", "T"),
    ("eq", "%r = llvm.icmp \"eq\" %a, %b : T", "i1"),
    ("ne", "%r = llvm.icmp \"ne\" %a, %b : T", "i1"),
    ("slt", "%r = llvm.icmp \"slt\" %a, %b : T", "i1"),
    ("sge", "%r = llvm.icmp \"sge\" %a, %b : T", "i1"),
    ("ult", "%r = llvm.icmp \"ult\" %a, %b : T", "i1"),
    ("uge", "%r = llvm.icmp \"uge\" %a, %b : T", "i1"),
    ("eq 0", "%k = llvm.mlir.constant(0 : T) : T\n%r = llvm.icmp \"eq\" %a, %k : T", "i1"),
    ("ne 0", "%k = llvm.mlir.constant(0 : T) : T\n%r = llvm.icmp \"ne\" %a, %k : T", "i1"),
    ("slt 0", "%k = llvm.mlir.constant(0 : T) : T\n%r = llvm.icmp \"slt\" %a, %k : T", "i1"),
    ("sgt 0", "%k = llvm.mlir.constant(0 : T) : T\n%r = llvm.icmp \"sgt\" %a, %k : T", "i1"),
    ("sgt -1", "%k = llvm.mlir.constant(-1 : T) : T\n%r = llvm.icmp \"sgt\" %a, %k : T", "i1"),
    ("eq 5", "%k = llvm.mlir.constant(5 : T) : T\n%r = llvm.icmp \"eq\" %a, %k : T", "i1"),
    ("ult 5", "%k = llvm.mlir.constant(5 : T) : T\n%r = llvm.icmp \"ult\" %a, %k : T", "i1"),
    ("a - b == 0", "%k = llvm.mlir.constant(0 : T) : T\n%d = llvm.sub %a, %b : T\n%r = llvm.icmp \"eq\" %d, %k : T", "i1"),
    ("a & b == 0", "%k = llvm.mlir.constant(0 : T) : T\n%d = llvm.and %a, %b : T\n%r = llvm.icmp \"eq\" %d, %k : T", "i1"),
    ("a & 4 != 0", "%k = llvm.mlir.constant(0 : T) : T\n%m = llvm.mlir.constant(4 : T) : T\n%d = llvm.and %a, %m : T\n%r = llvm.icmp \"ne\" %d, %k : T", "i1"),
    ("select", "%c = llvm.icmp \"slt\" %a, %b : T\n%r = llvm.select %c, %a, %b : i1, T", "T"),
    ("select == 0", "%k = llvm.mlir.constant(0 : T) : T\n%c = llvm.icmp \"eq\" %a, %k : T\n%r = llvm.select %c, %b, %a : i1, T", "T"),
    ("sext", "%r = llvm.sext %a : T to i64", "i64"),
    ("zext", "%r = llvm.zext %a : T to i64", "i64"),
    ("trunc sext", "%n = llvm.trunc %a : T to i1\n%r = llvm.sext %n : i1 to i64", "i64"),
    ("gep", "%nul = llvm.mlir.zero : !llvm.ptr\n%g = llvm.getelementptr %nul[%a] : (!llvm.ptr, T) -> !llvm.ptr, i32\n%r = llvm.ptrtoint %g : !llvm.ptr to i64", "i64"),
    ("zeroext arg", "%r = llvm.call @zext_arg(%a) : (T {llvm.zeroext}) -> i64", "i64"),
    ("signext arg", "%r = llvm.call @sext_arg(%a) : (T {llvm.signext}) -> i64", "i64"),
    ("sitofp", "%f = llvm.sitofp %a : T to f64\n%r = llvm.bitcast %f : f64 to i64", "i64"),
    ("uitofp", "%f = llvm.uitofp %a : T to f64\n%r = llvm.bitcast %f : f64 to i64", "i64"),
    ("ctpop", "%r = llvm.intr.ctpop(%a) : (T) -> T", "T"),
    ("ctlz", "%r = \"llvm.intr.ctlz\"(%a) <{is_zero_poison = false}> : (T) -> T", "T"),
    ("cttz", "%r = \"llvm.intr.cttz\"(%a) <{is_zero_poison = false}> : (T) -> T", "T"),
    ("bitreverse", "%r = llvm.intr.bitreverse(%a) : (T) -> T", "T"),
    ("abs", "%r = \"llvm.intr.abs\"(%a) <{is_int_min_poison = false}> : (T) -> T", "T"),
    ("smax", "%r = llvm.intr.smax(%a, %b) : (T, T) -> T", "T"),
    ("smin", "%r = llvm.intr.smin(%a, %b) : (T, T) -> T", "T"),
    ("umax", "%r = llvm.intr.umax(%a, %b) : (T, T) -> T", "T"),
    ("umin", "%r = llvm.intr.umin(%a, %b) : (T, T) -> T", "T"),
    ("sadd.sat", "%r = llvm.intr.sadd.sat(%a, %b) : (T, T) -> T", "T"),
    ("uadd.sat", "%r = llvm.intr.uadd.sat(%a, %b) : (T, T) -> T", "T"),
    ("ssub.sat", "%r = llvm.intr.ssub.sat(%a, %b) : (T, T) -> T", "T"),
    ("usub.sat", "%r = llvm.intr.usub.sat(%a, %b) : (T, T) -> T", "T"),
    ("fshl", "%r = llvm.intr.fshl(%a, %b, %amt) : (T, T, T) -> T", "T"),
    ("rotl", "%r = llvm.intr.fshl(%a, %a, %amt) : (T, T, T) -> T", "T"),
    ("sadd overflows", "%p = \"llvm.intr.sadd.with.overflow\"(%a, %b) : (T, T) -> !llvm.struct<(T, i1)>\n%r = llvm.extractvalue %p[1] : !llvm.struct<(T, i1)>", "i1"),
    ("uadd overflows", "%p = \"llvm.intr.uadd.with.overflow\"(%a, %b) : (T, T) -> !llvm.struct<(T, i1)>\n%r = llvm.extractvalue %p[1] : !llvm.struct<(T, i1)>", "i1"),
    ("smul overflows", "%p = \"llvm.intr.smul.with.overflow\"(%a, %b) : (T, T) -> !llvm.struct<(T, i1)>\n%r = llvm.extractvalue %p[1] : !llvm.struct<(T, i1)>", "i1"),
    ("umul overflows", "%p = \"llvm.intr.umul.with.overflow\"(%a, %b) : (T, T) -> !llvm.struct<(T, i1)>\n%r = llvm.extractvalue %p[1] : !llvm.struct<(T, i1)>", "i1"),
];

/// `i1` 上有意义的
const BOOL_OPS: &[(&str, &str, &str)] = &[
    ("and", "%r = llvm.and %a, %b : T", "T"),
    ("or", "%r = llvm.or %a, %b : T", "T"),
    ("xor", "%r = llvm.xor %a, %b : T", "T"),
    ("add", "%r = llvm.add %a, %b : T", "T"),
    ("eq", "%r = llvm.icmp \"eq\" %a, %b : T", "T"),
    ("ult", "%r = llvm.icmp \"ult\" %a, %b : T", "T"),
    ("slt", "%r = llvm.icmp \"slt\" %a, %b : T", "T"),
    ("select", "%r = llvm.select %a, %x, %y0 : T, i64", "i64"),
    ("zext", "%r = llvm.zext %a : T to i64", "i64"),
    ("sext", "%r = llvm.sext %a : T to i64", "i64"),
    ("uitofp", "%f = llvm.uitofp %a : T to f64\n%r = llvm.bitcast %f : f64 to i64", "i64"),
    ("sitofp", "%f = llvm.sitofp %a : T to f64\n%r = llvm.bitcast %f : f64 to i64", "i64"),
    ("zeroext arg", "%r = llvm.call @zext_arg(%a) : (T {llvm.zeroext}) -> i64", "i64"),
    ("signext arg", "%r = llvm.call @sext_arg(%a) : (T {llvm.signext}) -> i64", "i64"),
];

/// 实参怎么来、结果怎么用
#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// 截断来的，零扩展后返回
    Value,
    /// 判非零再跳转（`i1` 直接跳转）：看比较并进跳转的写法
    Branch,
    /// 按值分派：几个稀疏的分支、连续的分支（跳转表）
    Switch(bool),
    /// 直接收窄整数的实参、返回窄整数
    Narrow,
}

/// 函数 @f：两个实参（截）成 t，算 op；没有意义的组合为 None
fn module(op: &str, ret: &str, t: &str, how: Use) -> Option<String> {
    let w: u32 = t[1..].parse().unwrap();
    let ret = if ret == "T" { t } else { ret };
    let leaf = |k: i64| format!("^b{k}:\n%v{k} = llvm.mlir.constant({} : i64) : i64\nllvm.return %v{k} : i64\n", 100 + k);
    let tail = match how {
        Use::Branch if ret == "i1" => format!("llvm.cond_br %r, ^b0, ^b1\n{}{}", leaf(0), leaf(1)),
        Use::Branch => format!("%z = llvm.mlir.constant(0 : {ret}) : {ret}\n%nz = llvm.icmp \"ne\" %r, %z : {ret}\nllvm.cond_br %nz, ^b0, ^b1\n{}{}", leaf(0), leaf(1)),
        Use::Switch(_) if ret != t || w == 1 => return None,
        Use::Switch(dense) => {
            let ks: &[i64] = if dense { &[0, 1, 2, 3, 4, 5, 6, 7] } else { &[-1, 0, 85] };
            let arms: Vec<String> = ks.iter().map(|k| format!("{k}: ^b{}", k + 1)).collect();
            format!("llvm.switch %r : {ret}, ^b99 [{}]\n{}{}", arms.join(", "), ks.iter().map(|k| leaf(k + 1)).collect::<String>(), leaf(99))
        }
        Use::Narrow if ret != t => return None,
        Use::Narrow => format!("llvm.return %r : {ret}\n"),
        Use::Value if ret == "i64" => String::from("llvm.return %r : i64\n"),
        Use::Value => format!("%out = llvm.zext %r : {ret} to i64\nllvm.return %out : i64\n"),
    };
    let (sig, cast) = if how == Use::Narrow { (format!("(%a: {t}, %b: {t}) -> {t}"), String::new()) } else { (String::from("(%x: i64, %y0: i64) -> i64"), format!("%a = llvm.trunc %x : i64 to {t}\n%b = llvm.trunc %y0 : i64 to {t}\n")) };
    // 选的是 64 位实参本身，高位就是值的一部分
    if op.contains("%x") && how != Use::Value {
        return None;
    }
    // 移位量、除数先在窄类型里收进范围，不让高位的垃圾变成未定义行为
    let ranged = if w == 1 {
        String::new()
    } else {
        format!(
            "%am = llvm.mlir.constant({} : {t}) : {t}\n%amt = llvm.and %b, %am : {t}\n%seven = llvm.mlir.constant(7 : {t}) : {t}\n%one = llvm.mlir.constant(1 : {t}) : {t}\n%d0 = llvm.and %b, %seven : {t}\n%div = llvm.add %d0, %one : {t}\n",
            w - 1
        )
    };
    let op = op.replace("(T", &format!("({t}")).replace(" T", &format!(" {t}"));
    Some(format!("module {{\nllvm.func @zext_arg({t} {{llvm.zeroext}}) -> i64\nllvm.func @sext_arg({t} {{llvm.signext}}) -> i64\nllvm.func @f{sig} {{\n{cast}{ranged}{op}\n{tail}}}\n}}\n"))
}

/// 被调方按约定直接用 32 位寄存器：调用方要先扩展好
extern "C" fn zext_arg(x: u32) -> u64 {
    u64::from(x)
}

extern "C" fn sext_arg(x: i32) -> i64 {
    i64::from(x)
}

fn dialects() -> (Dialects, Context) {
    let mut ds = Dialects::new();
    ds.add(<Isa>::default());
    ds.add(FuncDialect::all());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    (ds, ctx)
}

/// 模块 `ir` 编好装进 JIT；选不了指令时给出原因
fn compile(ds: &Dialects, ctx: &Context, ir: &str) -> Result<JitEngine, String> {
    let mut cfg = ds.parse((&one_thread(), ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let behaviors = Behaviors::upstream(ds);
    PassManager::new().add(Select::new()).add(Alloc::new()).run((&one_thread(), PassCx::new(ctx, ds, &behaviors)), &mut ssa).map_err(|e| e.to_string())?;
    let m = ssa.block(ssa.cfg().top()).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(m).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(arch()), &b, Module::new(ds, ctx, &ssa, body));
    let mut jit = JitEngine::new(arch()).unwrap();
    let resolve = |n: &str| match n {
        "zext_arg" => Some(zext_arg as *const () as u64),
        "sext_arg" => Some(sext_arg as *const () as u64),
        _ => None,
    };
    jit.add(&one_thread(), &obj, &resolve).unwrap();
    Ok(jit)
}

/// 栈上来的窄实参（第 9 个起）同样只有低位有意义
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn stack_arguments_keep_only_their_bits() {
    let (ds, ctx) = dialects();
    for w in [1, 8, 16, 32] {
        let regs: String = (0..8).map(|i| format!("%{i}: i64, ")).collect();
        let ir = format!("module {{\nllvm.func @f({regs}%x: i{w}) -> i64 {{\n%r = llvm.zext %x : i{w} to i64\nllvm.return %r : i64\n}}\n}}\n");
        let jit = compile(&ds, &ctx, &ir).unwrap();
        // SAFETY: 装进去的 f 前 8 个实参占满参数寄存器，第 9 个在栈上占 8 字节
        let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(jit.function("f").unwrap().addr() as usize) };
        for x in [0, 1, 0x80, 0x1234_5678_9abc_def0, u64::MAX - 1, u64::MAX] {
            assert_eq!(f(0, 0, 0, 0, 0, 0, 0, 0, x), x & ((1 << w) - 1), "i{w}，{x:#x}");
        }
    }
}

/// 返回值带 `zeroext` / `signext`：由被调方扩展到 32 位，调用方直接当 32 位的用；没写属性的不保证，不查
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn extended_returns_fill_the_low_word() {
    let (ds, ctx) = dialects();
    for w in [1, 8, 16] {
        for (attr, signed) in [("zeroext", false), ("signext", true)] {
            let ir = format!("module {{\nllvm.func @f(%x: i64) -> (i{w} {{llvm.{attr}}}) {{\n%t = llvm.trunc %x : i64 to i{w}\nllvm.return %t : i{w}\n}}\n}}\n");
            let jit = compile(&ds, &ctx, &ir).unwrap();
            // SAFETY: 装进去的 f 收一个 i64，返回值扩展到了 32 位
            let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64) -> u32>(jit.function("f").unwrap().addr() as usize) };
            for x in [0, 1, 0x7f, 0x80, 0x7fff, 0x8000, 0x1234_5678_9abc_def0, u64::MAX] {
                let top = (x as u32) << (32 - w);
                let want = if signed { ((top as i32) >> (32 - w)) as u32 } else { top >> (32 - w) };
                assert_eq!(f(x), want, "i{w} {attr}，{x:#x}");
            }
        }
    }
}

/// 循环移位的方向与位移量对（上面只查高位不影响结果）：常量与可变位移，高位塞垃圾
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn rotates_turn_the_right_way() {
    let (ds, ctx) = dialects();
    for w in [8u32, 16, 32, 64] {
        let mask = u64::MAX >> (64 - w);
        for (op, left) in [("fshl", true), ("fshr", false)] {
            for fixed in [Some(1), Some(5), Some(w / 2), Some(w - 1), None] {
                let amt = fixed.map_or(String::from("%b"), |_| String::from("%k"));
                let k = fixed.map_or(String::new(), |k| format!("%k = llvm.mlir.constant({k} : i{w}) : i{w}\n"));
                let ir = format!("module {{\nllvm.func @f(%a: i{w}, %b: i{w}) -> i{w} {{\n{k}%r = llvm.intr.{op}(%a, %a, {amt}) : (i{w}, i{w}, i{w}) -> i{w}\nllvm.return %r : i{w}\n}}\n}}\n");
                let jit = compile(&ds, &ctx, &ir).unwrap();
                // SAFETY: 装进去的 f 收两个通用寄存器的实参、从通用寄存器返回
                let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64, u64) -> u64>(jit.function("f").unwrap().addr() as usize) };
                for x in [0, 1, 0x8123_4567_89ab_cdef, 0x5555_0000_ffff_8001, u64::MAX] {
                    for n in [0, 1, 7, w - 1, w, w + 3] {
                        let turn = fixed.unwrap_or(n) % w;
                        let (l, a) = (if left { turn } else { (w - turn) % w }, x & mask);
                        let want = if l == 0 { a } else { ((a << l) | (a >> (w - l))) & mask };
                        assert_eq!(f(x, u64::from(n)) & mask, want, "{op} i{w}，位移 {fixed:?} / {n}，{x:#x}");
                    }
                }
            }
        }
    }
}

/// 32 位循环移位的结果扩展到 64 位时高半为 0；夹在比较与跳转之间也不影响跳转（x86 的 `rol` / `ror` 改标志位）
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_rotate_leaves_the_high_half_and_the_branch_alone() {
    let (ds, ctx) = dialects();
    for (amt, k) in [("%k", "%k = llvm.mlir.constant(5 : i32) : i32\n"), ("%b", "")] {
        let ir = format!("module {{\nllvm.func @f(%a: i32, %b: i32) -> i64 {{\n{k}%c = llvm.icmp \"ult\" %a, %b : i32\n%r = llvm.intr.fshl(%a, %a, {amt}) : (i32, i32, i32) -> i32\n%z = llvm.zext %r : i32 to i64\nllvm.cond_br %c, ^x, ^y\n^x:\nllvm.return %z : i64\n^y:\n%m = llvm.mlir.constant(-1 : i64) : i64\n%n = llvm.xor %z, %m : i64\nllvm.return %n : i64\n}}\n}}\n");
        let jit = compile(&ds, &ctx, &ir).unwrap();
        // SAFETY: 装进去的 f 收两个通用寄存器的实参、从通用寄存器返回
        let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64, u64) -> u64>(jit.function("f").unwrap().addr() as usize) };
        for a in [0u32, 1, 4, 0x8000_0001, u32::MAX] {
            for b in [0u32, 1, 5, 31, u32::MAX] {
                let z = u64::from(a.rotate_left(if amt == "%k" { 5 } else { b % 32 }));
                assert_eq!(f(u64::from(a) | 0xdead_beef << 32, u64::from(b) | 0x1234_5678 << 32), if a < b { z } else { !z }, "位移 {amt}，{a:#x}、{b:#x}");
            }
        }
    }
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn the_bits_above_a_value_do_not_matter() {
    let (ds, ctx) = dialects();
    let (mut wrong, mut unsupported, mut ran) = (Vec::new(), Vec::new(), 0);
    for t in ["i1", "i8", "i16", "i32"] {
        let w: u32 = t[1..].parse().unwrap();
        let mask = (1u64 << w) - 1;
        for (name, op, ret) in if w == 1 { BOOL_OPS } else { OPS } {
            for (how, note) in [(Use::Value, ""), (Use::Branch, "，按结果跳转"), (Use::Switch(false), "，按结果 switch（稀疏）"), (Use::Switch(true), "，按结果 switch（连续）"), (Use::Narrow, "，窄实参与返回值")] {
                let Some(ir) = module(op, ret, t, how) else { continue };
                let what = format!("{name} {t}{note}");
                let jit = match compile(&ds, &ctx, &ir) {
                    Ok(jit) => jit,
                    Err(e) => {
                        unsupported.push(format!("{what}: {e}"));
                        continue;
                    }
                };
                ran += 1;
                // SAFETY: 装进去的 f 收两个通用寄存器的实参、从通用寄存器返回；窄整数只用低位，多给高位是约定允许的
                let raw = unsafe { core::mem::transmute::<usize, extern "C" fn(u64, u64) -> u64>(jit.function("f").unwrap().addr() as usize) };
                // 窄返回值的高位也不定义
                let f = |a, b| if how == Use::Narrow { raw(a, b) & mask } else { raw(a, b) };
                // i1 的 select 选的是 64 位实参本身，高位要留着
                let selects = op.contains("%x");
                let edge = [0, 1, 3, 5, 0x55, mask >> 1, (mask >> 1) + 1, mask - 1, mask].map(|x| x & mask);
                'args: for a in edge {
                    for b in edge {
                        let want = f(a, b);
                        for (ga, gb) in [(!mask, 0), (0, !mask), (!mask, !mask), (0x1234_5678_9abc_def0 & !mask, 0x0fed_cba9_8765_4321 & !mask)] {
                            let got = f(a | ga, b | gb);
                            if if selects { got & mask != want & mask } else { got != want } {
                                wrong.push(format!("{what}: f({a:#x}, {b:#x}) = {want:#x}，高位换成 {ga:#x}、{gb:#x} 后是 {got:#x}"));
                                break 'args;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("跑了 {ran} 个；选不了指令的 {} 个：\n{}", unsupported.len(), unsupported.join("\n"));
    assert!(wrong.is_empty(), "{} 处看了值以外的高位：\n{}", wrong.len(), wrong.join("\n"));
}
