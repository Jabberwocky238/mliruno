//! x86 方言整体（mod.rs）的单元测试。参考编码来自 llvm-mc -triple=x86_64（Intel 语法）。

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{At, Context, ControlFlowGraph, Fork, Op, RegionId, StaticSingleAssignment};

use super::*;
use crate::dialects::func::{FuncDialect, FuncOp};
use crate::{Dialects, Target};

/// x86 方言（加上装函数体用的 func 方言）
fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(X86::<Bits64>::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    d.add(f);
    d
}

/// 整段编码的字节（不许剩 fixup）
fn mc_bytes(ds: &Dialects, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Vec<u8> {
    let out = ds.print_mc(ctx, ssa, r, 0, 0).unwrap();
    assert!(out.fixups().is_empty(), "{:?}", out.fixups());
    out.into_parts().0
}

/// 用 `fill` 填一个 `func.func @f` 的函数体：先在草稿里填一遍，得到入口块的 live-in 类型作为函数签名
fn in_func(ssa: &mut StaticSingleAssignment<'_>, fill: impl Fn(&mut StaticSingleAssignment<'_>, RegionId)) -> RegionId {
    let mut cfg = ssa.cfg().fork();
    let mut draft = StaticSingleAssignment::new(&mut cfg);
    let dr = draft.create_region();
    fill(&mut draft, dr);
    let inputs = draft.block(draft.region(dr).blocks()[0]).args().iter().map(|&v| draft.value(v).ty()).collect();
    let func = FuncOp {
        sym_name: "f".into(),
        function_type: ssa.ctx().ty(TypeData::Function { inputs, results: Box::default() }),
        ..FuncOp::default()
    };
    let top = ssa.cfg().top();
    let op = ssa.create(func.to_op(ssa.ctx()));
    ssa.op_mut(op).insert(At::End(top));
    let r = ssa.op(op).regions()[0];
    fill(ssa, r);
    r
}

/// IR 文字里第一个 func.func 的函数体
fn func_body(ssa: &StaticSingleAssignment<'_>) -> RegionId {
    ssa.op(ssa.block(ssa.cfg().top()).first_op().unwrap()).regions()[0]
}

#[test]
fn registered() {
    let ds = dialects();
    let (ri, mi) = (ds.kind_of("x86.add_ri").unwrap(), ds.kind_of("x86.add_mi").unwrap());
    assert!(ds.by_mnemonic("x86", "add").contains(&ri));
    // `48 83 C0 01`：83 /0 的 r/m 是寄存器还是内存要看 ModRM，两个都是候选
    let word = u64::from_le_bytes([0x48, 0x83, 0xC0, 0x01, 0, 0, 0, 0]);
    let cands: Vec<_> = ds.by_word("x86", word).collect();
    assert!(cands.contains(&ri) && cands.contains(&mi), "{cands:?}");
}

/// 每个机器 op 都有编码（编码串写错编译不过），三种模式都查；没有固定编码的伪 op 由代码直接给出字节，一个不多一个不少
#[test]
fn every_op_has_an_encoding() {
    fn check<M: sdm::X86Mode>() {
        let mut ds = Dialects::new();
        ds.add(X86::<M>::default());
        let (some, none): (Vec<_>, Vec<_>) = (0u32..).map_while(|k| ds.op(k).map(|r| (k, r.name))).filter_map(|(k, n)| Some((n, ds.mc(k)?))).partition(|(_, m)| !m.patterns.is_empty());
        let mut none: Vec<_> = none.into_iter().map(|(n, _)| n).collect();
        none.sort_unstable();
        assert_eq!(none, ["asm_blob", "cfi", "fallthrough", "imm", "invoke", "landing_pad", "lea_tpoff"]);
        assert!(some.len() > 4000, "只查到 {} 条", some.len());
    }
    check::<Bits64>();
    check::<Bits32>();
    check::<Bits16>();
}

/// 几个线程同时第一次读汇编、编码、反汇编：查找表抢着建，结果都对
#[test]
fn first_use_from_threads() {
    for _ in 0..3 {
        let ds = dialects();
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let ctx = Context::new();
                    let mut cfg = ControlFlowGraph::new(&ctx);
                    let mut ssa = StaticSingleAssignment::new(&mut cfg);
                    let (r, back) = (ssa.create_region(), ssa.create_region());
                    ds.parse_asm("x86", &ctx, &mut ssa, r, "add rax, rcx\nmov r12d, 5").unwrap();
                    let bytes = mc_bytes(&ds, &ctx, &ssa, r);
                    assert_eq!(bytes, [0x48, 0x01, 0xC8, 0x41, 0xBC, 5, 0, 0, 0]);
                    ds.parse_mc("x86", &ctx, &mut ssa, back, &bytes).unwrap();
                    assert_eq!(mc_bytes(&ds, &ctx, &ssa, back), bytes);
                });
            }
        });
    }
}

/// 同一个类型重复注册照旧可以，从头登记
#[test]
fn registered_twice() {
    let mut d = X86::<Bits64>::default();
    let n = d.ops().len();
    d.register_op::<scalar::Leave64>();
    d.register_asm::<scalar::Leave64>();
    d.register_mc::<scalar::Leave64>();
    assert_eq!(d.ops().len(), n);
    let mut ds = Dialects::new();
    ds.add(d);
    let leave = ds.kind_of("x86.leave").unwrap();
    assert!(ds.by_mnemonic("x86", "leave").contains(&leave));
}

/// 同名的另一个类型不许盖掉前一个
#[test]
#[should_panic(expected = "op x86.leave 已由另一个类型注册")]
fn registered_by_another_type() {
    X86::<Bits64>::default().register_op::<scalar::Leave32>();
}

/// 查找表建好之后再加方言：新 op 也查得到
#[test]
fn added_after_lookup() {
    let mut ds = Dialects::new();
    let mut some = X86::<Bits64>::default();
    some.ops_mut().retain(|n| n != "add_ri");
    ds.add(some);
    assert!(!ds.by_mnemonic("x86", "add").is_empty());
    assert!(ds.kind_of("x86.add_ri").is_none());
    ds.add(X86::<Bits64>::default());
    let ri = ds.kind_of("x86.add_ri").unwrap();
    assert!(ds.by_mnemonic("x86", "add").contains(&ri));
    assert!(ds.by_word("x86", u64::from_le_bytes([0x48, 0x83, 0xC0, 0x01, 0, 0, 0, 0])).any(|k| k == ri));
}

/// 汇编 → StaticSingleAssignment → 机器码（与 llvm-mc 逐字节一致）/ 汇编 / IR 文字 → 读回
#[test]
fn round_trip() {
    let src = "add rax, rcx\nsub ecx, edx\nand dx, si\nxor sil, dil\ncmp r8, r9\ntest r10d, r11d\nadd rax, 1\nadc rcx, 1000\n\
               sub eax, 100000\nor byte ptr [rdi + 4*rsi + 8], 1\nadd rdx, qword ptr [rsp + 16]\nmov qword ptr [rbp - 8], rdx\n\
               mov rax, rbx\nmov r12d, 5\nmovabs rcx, 81985529216486895\nmov eax, dword ptr [rip + 16]\nlea rsi, [rdi + 2*rcx]\n\
               push rbx\npop r15\nnop\nint3\nud2\nhlt\nsyscall\ncall rax\nret\n";
    let expect: Vec<u8> = [
        &[0x48, 0x01, 0xC8][..],
        &[0x29, 0xD1],
        &[0x66, 0x21, 0xF2],
        &[0x40, 0x30, 0xFE],
        &[0x4D, 0x39, 0xC8],
        &[0x45, 0x85, 0xDA],
        &[0x48, 0x83, 0xC0, 0x01],
        &[0x48, 0x81, 0xD1, 0xE8, 0x03, 0x00, 0x00],
        &[0x2D, 0xA0, 0x86, 0x01, 0x00],
        &[0x80, 0x4C, 0xB7, 0x08, 0x01],
        &[0x48, 0x03, 0x54, 0x24, 0x10],
        &[0x48, 0x89, 0x55, 0xF8],
        &[0x48, 0x89, 0xD8],
        &[0x41, 0xBC, 0x05, 0x00, 0x00, 0x00],
        &[0x48, 0xB9, 0xEF, 0xCD, 0xAB, 0x89, 0x67, 0x45, 0x23, 0x01],
        &[0x8B, 0x05, 0x10, 0x00, 0x00, 0x00],
        &[0x48, 0x8D, 0x34, 0x4F],
        &[0x53],
        &[0x41, 0x5F],
        &[0x90],
        &[0xCC],
        &[0x0F, 0x0B],
        &[0xF4],
        &[0x0F, 0x05],
        &[0xFF, 0xD0],
        &[0xC3],
    ]
    .concat();
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, src).unwrap();
    });
    let entry = ssa.region(r).blocks()[0];
    let ops: Vec<_> = ssa.block(entry).ops().collect();
    // 数据流：sub ecx 读的 ecx 是 add 之前的入口值，adc 读的条件标志是 add rax, 1 的
    assert_eq!(ssa.op(ops[7]).get::<AdcRi>().unwrap().flags, ssa.op(ops[6]).results()[1]);
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    // 机器 op 只有通用格式：寄存器在值的类型上，内存操作数的其余部分在属性 `addr` 里
    assert!(ir.contains("\"x86.add_ri\"(%") && ir.contains("!x86.eflags") && ir.contains("addr = {scale = 4 : i64, disp = 8 : i64}"), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), expect);
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), src);

    // 机器码读回：同样的汇编与字节
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = in_func(&mut m, |s, r| {
        ds.parse_mc("x86", &ctx, s, r, &expect).unwrap();
    });
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), src);
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);
}

#[test]
fn branches() {
    let src = "\ttest eax, eax\n\tje short .Ldone\n.Lloop:\n\tsub eax, 1\n\tadd ecx, 2\n\tcmp ecx, edx\n\tjl short .Lloop\n\tjne .Lloop\n\
               .Ldone:\n\tjae short .Lend\n\tmov eax, ecx\n\tcall foo\n\tcall rdx\n\tjmp .Lend\n.Lend:\n\tret\n";
    let expect: Vec<u8> = [
        &[0x85, 0xC0][..],
        &[0x74, 0x10],
        &[0x83, 0xE8, 0x01],
        &[0x83, 0xC1, 0x02],
        &[0x39, 0xD1],
        &[0x7C, 0xF6],
        &[0x0F, 0x85, 0xF0, 0xFF, 0xFF, 0xFF],
        &[0x73, 0x0E],
        &[0x89, 0xC8],
        &[0xE8, 0x00, 0x00, 0x00, 0x00],
        &[0xFF, 0xD2],
        &[0xE9, 0x00, 0x00, 0x00, 0x00],
        &[0xC3],
    ]
    .concat();
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, src).unwrap();
    });
    // 入口、.Lloop、jne、.Ldone、mov…jmp、.Lend 共 6 块
    let blocks = ssa.region(r).blocks().to_vec();
    assert_eq!(blocks.len(), 6);
    let je = ssa.op(ssa.block(blocks[0]).last_op().unwrap()).get::<JccRel8>().unwrap();
    assert_eq!((je.cond, je.dest, je.fall), (4, blocks[3], blocks[1]));

    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), 1);
    assert_eq!((fixups[0].insn, fixups[0].len, fixups[0].at, &fixups[0].target), (24, 5, 1, &Target::Symbol("foo".into())));
    assert_eq!(fixups[0].kind, X86Fixups::PLT32);

    let asm = ds.print_asm(&ctx, &ssa, r).unwrap();
    assert_eq!(
        asm,
        "test eax, eax\nje short .LBB3\n.LBB1:\nsub eax, 1\nadd ecx, 2\ncmp ecx, edx\njl short .LBB1\n.LBB2:\njne .LBB1\n\
         .LBB3:\njae short .LBB5\n.LBB4:\nmov eax, ecx\ncall foo\ncall rdx\njmp .LBB5\n.LBB5:\nret\n"
    );

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    assert_eq!(ds.print_mc(&ctx, &back, func_body(&back), 0, 0).unwrap().into_parts().0, expect);

    // 机器码读回：call foo 只剩位移 0
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = m.create_region();
    ds.parse_mc("x86", &ctx, &mut m, mr, &expect).unwrap();
    assert_eq!(m.region(mr).blocks().len(), 6);
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), asm.replace("call foo", "call 0"));
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);
}

#[test]
fn branch_errors() {
    let ctx = Context::new();
    let ds = dialects();
    // rel8 越界：只有 -128..=127
    let mut src = String::from("je short .Lfar\n");
    for _ in 0..200 {
        src.push_str("nop\n");
    }
    src.push_str(".Lfar:\nret\n");
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_asm("x86", &ctx, &mut ssa, r, &src).unwrap();
    assert!(ds.print_mc(&ctx, &ssa, r, 0, 0).is_err());
}

#[test]
fn symbols() {
    let src = "call foo\nmov eax, dword ptr [rip + bar]\nlea rdi, [rip + bar+8]\nmov dword ptr [rcx + baz], edx\nadd qword ptr [rip + bar], 1\n";
    let expect: Vec<u8> = [
        &[0xE8, 0, 0, 0, 0][..],
        &[0x8B, 0x05, 0, 0, 0, 0],
        &[0x48, 0x8D, 0x3D, 0, 0, 0, 0],
        &[0x89, 0x91, 0, 0, 0, 0],
        &[0x48, 0x83, 0x05, 0, 0, 0, 0, 0x01],
    ]
    .concat();
    // （指令开头，字段在指令内的位置，种类，符号，加数）
    let want = [(0, 1, X86Fixups::PLT32, "foo", 0), (5, 2, X86Fixups::REL32, "bar", 0), (11, 3, X86Fixups::REL32, "bar", 8), (18, 2, X86Fixups::ABS32S, "baz", 0), (24, 3, X86Fixups::REL32, "bar", 0)];
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, src).unwrap();
    });
    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), want.len());
    for (f, &(insn, at, kind, sym, addend)) in fixups.iter().zip(&want) {
        assert_eq!((f.insn, f.at, f.addend), (insn, at, addend), "{f:?}");
        assert_eq!(f.kind, kind, "{f:?}");
        assert_eq!(f.target, Target::Symbol(sym.into()));
    }
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    assert_eq!(ds.print_asm(&ctx, &back, func_body(&back)).unwrap(), src);
}

/// 上游向量 op 的双重身份：operand 是寄存器类型时可汇编 / 编码、机器码读回不变；
/// 同一个 op 的 operand 换成 `vector<..>`（寄存器分配之前的 IR）时不能汇编。
/// 寄存器形式的 IR 写通用格式（custom 格式写不出各值的寄存器），经 IR 文字往返不变。
#[test]
fn vector_dual_identity() {
    let src = "vrsqrtps ymm0, ymm1\nvdpps ymm2, ymm0, ymm3, 255\nvpdpbssd xmm4, xmm5, xmm6\nvpdpbssd zmm16, zmm17, zmm31\n\
               vdpbf16ps ymm7, ymm8, ymm9\nvcvtneps2bf16 xmm10, ymm7\ntilezero tmm0\ntdpbsud tmm0, tmm1, tmm2\ntdpbf16ps tmm3, tmm4, tmm5\n";
    let expect: Vec<u8> = [
        &[0xC5, 0xFC, 0x52, 0xC1][..],
        &[0xC4, 0xE3, 0x7D, 0x40, 0xD3, 0xFF],
        &[0xC4, 0xE2, 0x53, 0x50, 0xE6],
        &[0x62, 0x82, 0x77, 0x40, 0x50, 0xC7],
        &[0x62, 0xD2, 0x3E, 0x28, 0x52, 0xF9],
        &[0x62, 0x72, 0x7E, 0x28, 0x72, 0xD7],
        &[0xC4, 0xE2, 0x7B, 0x49, 0xC0],
        &[0xC4, 0xE2, 0x6A, 0x5E, 0xC1],
        &[0xC4, 0xE2, 0x52, 0x5C, 0xDC],
    ]
    .concat();
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, src).unwrap();
    });
    let ops: Vec<_> = ssa.block(ssa.region(r).blocks()[0]).ops().collect();
    // 数据流：vdpps 读的 ymm0 是 vrsqrtps 的结果，vcvtneps2bf16 读的 ymm7 是 vdpbf16ps 的结果，tdpbsud 累加 tilezero 的结果
    assert_eq!(ssa.op(ops[1]).get::<DotOp>().unwrap().a, ssa.op(ops[0]).results()[0]);
    assert_eq!(ssa.op(ops[5]).get::<CvtPackedF32ToBF16Op>().unwrap().a, ssa.op(ops[4]).results()[0]);
    assert_eq!(ssa.op(ops[7]).get::<TileMulIOp>().unwrap().acc, ssa.op(ops[6]).results()[0]);
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("\"x86.avx.rsqrt\"(%arg0) : (!x86.ymm<1, f32>) -> !x86.ymm<0, f32>") && ir.contains("!x86.tmm<4, bf16>"), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), expect);
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), src);

    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = in_func(&mut m, |s, r| {
        ds.parse_mc("x86", &ctx, s, r, &expect).unwrap();
    });
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), src);

    // 寄存器分配之前：operand 还是向量类型
    let ir = "func.func @f(%arg0: vector<8xf32>) {\n  %0 = x86.avx.rsqrt %arg0 : vector<8xf32>\n}\n";
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let pre = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &pre, false), ir);
    let err = ds.print_asm(&ctx, &pre, func_body(&pre)).unwrap_err();
    assert!(alloc::format!("{err}").contains("尚未分配"), "{err}");
}

#[test]
fn amx_sibmem() {
    // sibmem 总带 SIB（`[rax]` 也是）；r16..r31 只能走 EVEX；ldtilecfg 隐式写 tmm0..7
    let src = "tileloadd tmm1, [rax]\nldtilecfg [r28 + 4*r29 + 291]\ntilestored [r28 + 4*r29 + 291], tmm6\n\
               tileloaddt1 tmm6, [rax + 4*rbx + 123]\ntilemovrow zmm22, tmm0, edx\ntcvtrowd2ps zmm22, tmm5, 123\n\
               {evex} tileloadd tmm6, [rax + 4*rbx + 123]\n";
    let expect: Vec<u8> = [
        &[0xC4, 0xE2, 0x7B, 0x4B, 0x0C, 0x20][..],
        &[0x62, 0x9A, 0x78, 0x08, 0x49, 0x84, 0xAC, 0x23, 0x01, 0x00, 0x00],
        &[0x62, 0x9A, 0x7A, 0x08, 0x4B, 0xB4, 0xAC, 0x23, 0x01, 0x00, 0x00],
        &[0xC4, 0xE2, 0x79, 0x4B, 0x74, 0x98, 0x7B],
        &[0x62, 0xE2, 0x6D, 0x48, 0x4A, 0xF0],
        &[0x62, 0xE3, 0x7E, 0x48, 0x07, 0xF5, 0x7B],
        &[0x62, 0xF2, 0x7F, 0x08, 0x4B, 0x74, 0x98, 0x7B],
    ]
    .concat();
    let ctx = Context::new();
    let ds = dialects();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, src).unwrap();
    });
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = in_func(&mut m, |s, r| {
        ds.parse_mc("x86", &ctx, s, r, &expect).unwrap();
    });
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), src);
    // 没有 SIB 的同一 opcode 不是 tileloadd（`[rax]` 的 ModRM 直接寻址）
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut n = StaticSingleAssignment::new(&mut cfg);
    let nr = n.create_region();
    assert!(ds.parse_mc("x86", &ctx, &mut n, nr, &[0xC4, 0xE2, 0x7B, 0x4B, 0x08]).is_err());
}

/// 整段汇编编码，再把编码读回、重新编码与打印再读入，字节都不变（`ds` 已按模式建好）
fn check_long_tail(ds: &Dialects, src: &str, expect: &[u8]) {
    let ctx = Context::new();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, src).unwrap_or_else(|e| panic!("{e}"));
    });
    assert_eq!(mc_bytes(ds, &ctx, &ssa, r), expect);
    let text = ds.print_asm(&ctx, &ssa, r).unwrap();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut again = StaticSingleAssignment::new(&mut cfg);
    let ar = in_func(&mut again, |s, r| {
        ds.parse_asm("x86", &ctx, s, r, &text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    });
    assert_eq!(mc_bytes(ds, &ctx, &again, ar), expect, "{text}");
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = in_func(&mut m, |s, r| {
        ds.parse_mc("x86", &ctx, s, r, expect).unwrap_or_else(|e| panic!("{e}"));
    });
    assert_eq!(mc_bytes(ds, &ctx, &m, mr), expect);
}

#[test]
fn long_tail_64() {
    // 两个立即数、写死 ModRM 的 4 字节 opcode、别名、同一寄存器两种位宽、EVEX.U = 0、间接调用 / 跳转、远返回、落单的前缀
    let src = "enter 31438, 127\nextrq xmm0, 3, 2\ninsertq xmm0, xmm1, 5, 6\nhreset 1\nxstorerng\n\
               cmpbexadd dword ptr [r8 + 4*rax + 291], ecx, eax\nvpgatherqd ymm11 {k1}, dword ptr [r14 + 8*zmm11]\n\
               vbroadcastss zmm18 {k2}, xmm18\nmovsx ax, al\nvcvttps2qqs ymm22 {k7} {z}, xmm23, {sae}\n\
               call qword ptr [rax]\nnotrack call qword ptr [rax]\nretfq 8\nlock\nrep\nrex64\njmp qword ptr [rax + 8]\n\
               vpmaxuw xmm1, xmm1, xmmword ptr [rdx]\n";
    let expect: Vec<u8> = [
        &[0xC8, 0xCE, 0x7A, 0x7F][..],
        &[0x66, 0x0F, 0x78, 0xC0, 0x03, 0x02],
        &[0xF2, 0x0F, 0x78, 0xC1, 0x05, 0x06],
        &[0xF3, 0x0F, 0x3A, 0xF0, 0xC0, 0x01],
        &[0x0F, 0xA7, 0xC0],
        &[0xC4, 0xC2, 0x79, 0xE6, 0x8C, 0x80, 0x23, 0x01, 0x00, 0x00],
        &[0x62, 0x12, 0x7D, 0x49, 0x91, 0x1C, 0xDE],
        &[0x62, 0xA2, 0x7D, 0x4A, 0x18, 0xD2],
        &[0x66, 0x0F, 0xBE, 0xC0],
        &[0x62, 0xA5, 0x79, 0x9F, 0x6D, 0xF7],
        &[0xFF, 0x10],
        &[0x3E, 0xFF, 0x10],
        &[0x48, 0xCA, 0x08, 0x00],
        &[0xF0],
        &[0xF3],
        &[0x48],
        &[0xFF, 0x60, 0x08],
        // VEX 的 opcode 3E 不是 notrack
        &[0xC4, 0xE2, 0x71, 0x3E, 0x0A],
    ]
    .concat();
    check_long_tail(&dialects(), src, &expect);
}

#[test]
fn long_tail_32() {
    // 32 位模式：内存不写宽度取 32 位、远调用、16 位寻址的行、落单的 data16
    let src = "call dword ptr [ebx]\nnotrack call ecx\nlcall 2, 4660\nlcall [32493]\nret 8\n\
               enqcmd di, zmmword ptr [bx + di]\numonitor ax\npopcnt ax, word ptr [eax + 4096]\ndata16\niretd\n";
    let expect: Vec<u8> = [
        &[0xFF, 0x13][..],
        &[0x3E, 0xFF, 0xD1],
        &[0x9A, 0x34, 0x12, 0x00, 0x00, 0x02, 0x00],
        &[0xFF, 0x1D, 0xED, 0x7E, 0x00, 0x00],
        &[0xC2, 0x08, 0x00],
        &[0x67, 0xF2, 0x0F, 0x38, 0xF8, 0x39],
        &[0x67, 0xF3, 0x0F, 0xAE, 0xF0],
        &[0x66, 0xF3, 0x0F, 0xB8, 0x80, 0x00, 0x10, 0x00, 0x00],
        &[0x66],
        &[0xCF],
    ]
    .concat();
    let mut d = Dialects::new();
    d.add(X86::<Bits32>::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    d.add(f);
    check_long_tail(&d, src, &expect);
}

/// 可能展开的调用与落地标记的 IR 文字：读回再打印不变；改坏一处就读不进
#[test]
fn invoke_ir_text() {
    let ir = r#"module {
  func.func @f(%arg0: !x86.r64<7>, %arg1: !x86.r64<0>, %arg2: !x86.r64<4>) {
    %0:2 = x86.invoke @g implicit(%arg0 : !x86.r64<7>) to ^bb1(%arg0 : !x86.r64<7>) unwind ^bb2 : -> !x86.r64<0>, !x86.r64<2>
  ^bb1(%1: !x86.r64<7>):
    %2:2 = x86.invoke %arg1, %arg2 to ^bb3 unwind ^bb2 : !x86.r64<0>, !x86.r64<4> -> !x86.r64<0>, !x86.r64<2>
  ^bb2:
    x86.landing_pad @rust_eh_personality catch
    "x86.ud2"() : () -> ()
  ^bb3:
    x86.landing_pad @rust_eh_personality
    "x86.ud2"() : () -> ()
  }
}
"#;
    let mut ds = dialects();
    ds.add(crate::dialect!(Builtin));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    // 读入、校验、再打印（去掉打印器给块写的前驱注释）
    let read = |src: &str| {
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).map_err(|e| e.to_string())?;
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let root = ssa.block(ssa.cfg().top()).first_op().unwrap();
        ds.verify((&crate::test_exec(), &ctx), &ssa, root).map_err(|e| e.1.to_string())?;
        let text = ds.print((&crate::test_exec(), &ctx), &ssa, false);
        Ok::<_, String>(text.lines().map(|l| l.split("  //").next().unwrap_or(l)).fold(String::new(), |s, l| s + l + "\n"))
    };
    assert_eq!(read(ir).unwrap(), ir);
    for (from, to) in [("invoke %arg1, %arg2", "invoke %arg1"), ("invoke @g implicit", "invoke implicit"), ("landing_pad @rust_eh_personality catch", "landing_pad catch")] {
        assert!(ir.contains(from));
        assert!(read(&ir.replacen(from, to, 1)).is_err(), "{to}");
    }
}
