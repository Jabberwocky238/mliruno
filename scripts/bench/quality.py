#!/usr/bin/env python3
"""编译结果质量（bench 输入）：同一输入、同一 pass，opt 与 mlir-opt 的输出是否逐字一致；不一致时各自剩下的 op 数。

用法：quality.py <opt> 200x50,2000x50,10000x80
"""
import os,re,subprocess,sys,tempfile
O=sys.argv[1]; M=os.path.expanduser('~/llvm-project/build-mlir/bin/mlir-opt')
GEN=os.path.join(os.path.dirname(os.path.abspath(__file__)),'gen.py')
PASSES={"parse+print":[],"canonicalize":["--canonicalize"],"cse":["--cse"],"canon,cse":["--canonicalize","--cse"],
 "f(canon)":["--pass-pipeline=builtin.module(func.func(canonicalize))"],"f(cse)":["--pass-pipeline=builtin.module(func.func(cse))"],
 "f(canon,cse)":["--pass-pipeline=builtin.module(func.func(canonicalize,cse))"]}
OP=re.compile(r'^\s*(?:%[\w#:, %]+=\s*)?"?([a-z_]+\.[a-z_.]+|return)\b')
def ops(t): return sum(1 for l in t.splitlines() if OP.match(l))
with tempfile.TemporaryDirectory() as d:
    for size in sys.argv[2].split(','):
        n,k=size.split('x'); p=os.path.join(d,'in.mlir')
        with open(p,'w') as f: subprocess.run([sys.executable,GEN,n,k],stdout=f,check=True)
        print(f"## {size}")
        for name,args in PASSES.items():
            a=subprocess.run([O,*args,p],capture_output=True,text=True).stdout
            b=subprocess.run([M,*args,p],capture_output=True,text=True).stdout
            na=[l for l in a.splitlines() if l.strip()]; nb=[l for l in b.splitlines() if l.strip()]
            same=na==nb
            print(f"  {name:<14} {'一致' if same else '不一致'}  op 数 opt={ops(a)} mlir-opt={ops(b)}")
