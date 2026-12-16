#!/usr/bin/env python3
"""riscvc 的端到端对拍搬到 mliruno：同一份 C 源出的 llvm 方言（`.mlir`）经 uno-opt（llvm-sroa、mem2reg、instcombine、inline、llvm-sroa、mem2reg、instcombine、gvn、instcombine、llvm-tailcallelim、instcombine、llvm-indvars、instcombine、llvm-loop-unroll、instcombine、llvm-sroa、mem2reg、instcombine、gvn、instcombine、llvm-licm、cse、
convert-llvm-to-riscv、riscv-regalloc，经 mlirtarget 出 `.o`）与 uno-ld（mlirtarget 的链接器 + 链接脚本），与同源的 `.ll` 经 llc + ld.lld，各链一个 ELF，在 qemu-riscv32 里从 main 跑，比结果。

用例取自 exts/riscvc/tests/fixtures（不复制）：
  programs  手写的小程序（main 回校验和）
  unit      compiler-rt builtins 的单元测试（自检，过了回 0）
被测的 builtins（fixtures/builtins/*.O2）两边各编各的；桩（fixtures/support/<abi>/）两边共用；两边都没定义的函数补一个 `ebreak` 桩。
`.ll` 里每个函数写死的 target-features 去掉、target-abi 换成这次的（同 riscvc）。

用法：parity.py [--abi ilp32d] [--level O2] [--set programs,unit] [--only 名字…] [--keep]
需要：uno-opt / uno-ld（UNO_BIN 目录，缺省 target/release）、~/llvm-project/build/bin 的 llc / ld.lld / llvm-mc / llvm-readelf（LLVM_BIN）、
docker 镜像 mliruno-cross（qemu-riscv32）。
"""
import argparse, concurrent.futures as cf, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
FIX = os.path.join(REPO, 'exts/riscvc/tests/fixtures')
UNO_BIN = os.environ.get('UNO_BIN', os.path.join(REPO, 'target/release'))
UNO_OPT = os.path.join(UNO_BIN, 'uno-opt')
UNO_LD = os.path.join(UNO_BIN, 'uno-ld')
LLVM = os.environ.get('LLVM_BIN', os.path.expanduser('~/llvm-project/build/bin'))
# 同 riscvc 的 SCRIPT，入口换成下面的 _start；权限不同的节按页对齐（qemu 按页映射，同一页里后映射的段会改掉前一段的权限）
SCRIPT = """ENTRY(_start)
SECTIONS {
  . = 0x10000;
  .text : { *(.text*) }
  . = ALIGN(0x1000);
  .rodata : { *(.rodata*) *(.srodata*) }
  . = ALIGN(0x1000);
  .data : { *(.data*) *(.sdata*) }
  .bss : { *(.bss*) *(.sbss*) *(COMMON) }
}
"""
# 从 main(0, 0) 跑，返回值（a0）以 8 位十六进制打到 stdout，退出码 0；桩里的 ebreak 让 qemu 以 SIGTRAP 结束
START = """    .text
    .globl _start
_start:
    li a0, 0
    li a1, 0
    call main
    mv s0, a0
    addi sp, sp, -16
    li t0, 28
1:  srl t1, s0, t0
    andi t1, t1, 15
    li t2, 10
    blt t1, t2, 2f
    addi t1, t1, 87
    j 3f
2:  addi t1, t1, 48
3:  sb t1, 0(sp)
    li a0, 1
    mv a1, sp
    li a2, 1
    li a7, 64
    ecall
    addi t0, t0, -4
    bgez t0, 1b
    li a0, 0
    li a7, 93
    ecall
"""
MARCH = {'ilp32d': ('rv32imafdc', '+m,+a,+f,+d,+c,+zicsr,+zmmul'), 'ilp32f': ('rv32imafc', '+m,+a,+f,+c,+zicsr,+zmmul'), 'ilp32': ('rv32imac', '+m,+a,+c,+zicsr,+zmmul')}


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def llc(ll, out, abi):
    text = open(ll).read()
    text = re.sub(r'"target-features"="[^"]*"', '', text)
    text = text.replace('!"target-abi", !"ilp32f"', f'!"target-abi", !"{abi}"')
    r = run([f'{LLVM}/llc', '-mtriple=riscv32', f'-mattr={MARCH[abi][1]},-relax', f'-target-abi={abi}', '-O2', '-filetype=obj', '-', '-o', out], input=text)
    return None if r.returncode == 0 else r.stderr.strip().splitlines()[-1:]


def ours(mlir, out, abi):
    m = MARCH[abi][0]
    pipeline = f'builtin.module(llvm-sroa{{ptr-bits=32}},mem2reg,instcombine,inline{{default-pipeline= callee-limit=50}},llvm-const-copy-elim,llvm-sroa{{ptr-bits=32}},mem2reg,instcombine,gvn{{ptr-bits=32}},instcombine,llvm-tailcallelim,instcombine,llvm-indvars,llvm-constraint-elim,instcombine,llvm-loop-unroll,instcombine,llvm-sroa{{ptr-bits=32}},mem2reg,instcombine,gvn{{ptr-bits=32}},instcombine,llvm-licm,cse,llvm-div-by-constant,llvm-remat-constants,convert-llvm-to-riscv{{march={m} abi={abi}}},riscv-sched,riscv-regalloc{{march={m}}})'
    r = run([UNO_OPT, mlir, '--target=riscv32', f'-march={m}', f'-mabi={abi}', '-p', pipeline, '-c', '-o', out])
    if r.returncode == 0:
        return None
    lines = [l for l in r.stderr.strip().splitlines() if l.strip()]
    if not lines:
        return ['（无输出）']
    # 去掉 `<路径>[:行:列]: error: ` 前缀，只留"<pass 名>: 原因"
    msg = re.sub(r'^.*?error: ', '', lines[-1])
    # 同类合在一起：全局的名字与初值细节不要
    msg = re.sub(r'llvm\.mlir\.global @\S+：不支持的初值 (\w+).*', r'llvm.mlir.global：不支持的初值 \1', msg)
    return [msg]


def symbols(objs):
    """各目标文件里定义了的、用到而没定义的全局符号（llvm-readelf --syms）"""
    r = run([f'{LLVM}/llvm-readelf', '--syms', '--wide'] + objs)
    defined, used = set(), set()
    for l in r.stdout.splitlines():
        # Num: Value Size Type Bind Vis Ndx Name
        p = l.split()
        if len(p) < 8 or not p[0].endswith(':') or p[4] not in ('GLOBAL', 'WEAK'):
            continue
        (used if p[6] == 'UND' else defined).add(p[7])
    return defined, used


def stubs(objs, out, abi):
    defined, used = symbols(objs)
    asm = '    .text\n' + ''.join(f'    .globl {n}\n{n}:\n    ebreak\n' for n in sorted(used - defined))
    r = run([f'{LLVM}/llvm-mc', '-triple=riscv32', f'-mattr={MARCH[abi][1]}', '-filetype=obj', '-', '-o', out], input=asm)
    assert r.returncode == 0, r.stderr


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--abi', default='ilp32d', choices=sorted(MARCH))
    ap.add_argument('--level', default='O2', choices=['O0', 'O2'])
    ap.add_argument('--set', default='programs,unit')
    ap.add_argument('--only', nargs='*', default=[])
    ap.add_argument('--keep', action='store_true')
    a = ap.parse_args()
    tmp = tempfile.mkdtemp(prefix='parity-')
    jobs = os.cpu_count() or 4
    abi = a.abi
    # 共用的：启动、桩、链接脚本
    open(f'{tmp}/start.s', 'w').write(START)
    assert run([f'{LLVM}/llvm-mc', '-triple=riscv32', f'-mattr={MARCH[abi][1]}', '-filetype=obj', f'{tmp}/start.s', '-o', f'{tmp}/start.o']).returncode == 0
    open(f'{tmp}/link.ld', 'w').write(SCRIPT)
    support = [os.path.join(FIX, 'support', abi, n) for n in ('support.o', 'mulsi3.o')]
    # builtins：两边各编
    bdir = os.path.join(FIX, 'builtins')
    names = sorted(f[:-len('.O2.mlir')] for f in os.listdir(bdir) if f.endswith('.O2.mlir'))
    os.makedirs(f'{tmp}/b/ours'), os.makedirs(f'{tmp}/b/ref')

    def builtin(n):
        e1 = ours(f'{bdir}/{n}.O2.mlir', f'{tmp}/b/ours/{n}.o', abi)
        e2 = llc(f'{bdir}/{n}.O2.ll', f'{tmp}/b/ref/{n}.o', abi)
        return n, e1, e2

    bad_builtins = {}
    with cf.ThreadPoolExecutor(jobs) as ex:
        for n, e1, e2 in ex.map(builtin, names):
            if e2:
                sys.exit(f'llc 编不过 builtin {n}：{e2}')
            if e1:
                bad_builtins[n] = e1
    ours_b = sorted(f'{tmp}/b/ours/{f}' for f in os.listdir(f'{tmp}/b/ours'))
    ref_b = sorted(f'{tmp}/b/ref/{f}' for f in os.listdir(f'{tmp}/b/ref'))
    print(f'builtins：{len(names) - len(bad_builtins)} / {len(names)} 个 uno-opt 编得过（编不过的那边用 llc 的目标文件）', flush=True)
    # 编不过的 builtin 用 llc 的顶上，免得牵连用到它的测试
    for n in bad_builtins:
        ours_b.append(f'{tmp}/b/ref/{n}.o')
    # 程序
    progs = []
    for s in a.set.split(','):
        d = os.path.join(FIX, s)
        for f in sorted(os.listdir(d)):
            if f.endswith(f'.{a.level}.mlir'):
                n = f[:-len(f'.{a.level}.mlir')]
                if not a.only or n in a.only:
                    progs.append((s, n, os.path.join(d, f), os.path.join(d, f'{n}.{a.level}.ll')))
    os.makedirs(f'{tmp}/p')

    def build(p):
        s, n, mlir, ll = p
        o, r = f'{tmp}/p/{n}.ours.o', f'{tmp}/p/{n}.ref.o'
        err = llc(ll, r, abi)
        if err:
            return n, 'skip', f'llc：{err}'
        err = ours(mlir, o, abi)
        if err:
            return n, 'compile', err[0]
        stub = f'{tmp}/p/{n}.stub.o'
        stubs([f'{tmp}/start.o', o, r] + ours_b + ref_b + support, stub, abi)
        lr = run([f'{LLVM}/ld.lld', '-T', f'{tmp}/link.ld', '-o', f'{tmp}/p/x_ref_{n}', f'{tmp}/start.o', r, stub] + support + ref_b)
        if lr.returncode:
            return n, 'skip', f'ld.lld：{lr.stderr.strip().splitlines()[:1]}'
        lo = run([UNO_LD, '-m', 'elf32lriscv', '-T', f'{tmp}/link.ld', '-o', f'{tmp}/p/x_ours_{n}', f'{tmp}/start.o', o, stub] + support + ours_b)
        if lo.returncode:
            return n, 'link', lo.stderr.strip().splitlines()[-1:][0] if lo.stderr.strip() else '?'
        return n, 'ok', ''

    results = {}
    with cf.ThreadPoolExecutor(jobs) as ex:
        for n, st, msg in ex.map(build, progs):
            results[n] = (st, msg)
    runnable = [n for n, (st, _) in results.items() if st == 'ok']
    # qemu：一次进容器跑完
    script = 'cd /w && for n in ' + ' '.join(runnable) + '; do for v in ref ours; do ' \
             'o=$(timeout 10 qemu-riscv32 ./x_${v}_$n 2>/dev/null); echo "$n $v $? $o"; done; done'
    tar = subprocess.Popen(['tar', 'cf', '-', '-C', f'{tmp}/p'] + [f'x_{v}_{n}' for n in runnable for v in ('ref', 'ours')], stdout=subprocess.PIPE)
    r = subprocess.run(['docker', 'run', '--rm', '-i', 'mliruno-cross', 'sh', '-c', 'mkdir /w && tar xf - -C /w && ' + script], stdin=tar.stdout, capture_output=True, text=True)
    got = {}
    for l in r.stdout.splitlines():
        p = l.split(' ', 3)
        if len(p) >= 3:
            got[(p[0], p[1])] = (p[2], p[3] if len(p) > 3 else '')
    counts = {}
    for n in sorted(results):
        st, msg = results[n]
        if st == 'ok':
            ref, me = got.get((n, 'ref')), got.get((n, 'ours'))
            if ref is None or me is None:
                st, msg = 'run', 'qemu 没跑'
            elif ref == me:
                st = 'pass'
            else:
                st, msg = 'diff', f'llc：退出 {ref[0]} a0={ref[1] or "-"}；ours：退出 {me[0]} a0={me[1] or "-"}'
        counts[st] = counts.get(st, 0) + 1
        if st != 'pass':
            print(f'{st:8} {n}: {msg}')
    total = len(results)
    print(f'== {a.abi} {a.level} {a.set}：' + '，'.join(f'{k} {v}' for k, v in sorted(counts.items())) + f'（共 {total}）')
    # 编不过的原因按次数排
    why = {}
    for n, (st, msg) in results.items():
        if st == 'compile':
            why.setdefault(msg, []).append(n)
    for n, e in bad_builtins.items():
        why.setdefault(e[0], []).append(f'builtin:{n}')
    for msg, ns in sorted(why.items(), key=lambda x: -len(x[1])):
        print(f'{len(ns):4}  {msg[:110]}  例：{"、".join(ns[:3])}')
    if a.keep:
        print(f'留下 {tmp}')
    else:
        shutil.rmtree(tmp)


if __name__ == '__main__':
    main()
