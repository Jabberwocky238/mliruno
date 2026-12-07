#!/usr/bin/env python3
"""编译结果质量（全部 fixture）：opt 与 mlir-opt 在只读写 / canonicalize / cse 下的输出对比；不一致时比较剩下的 op 数。

用法：fixture_quality.py <opt>
"""
import os,re,subprocess,collections,concurrent.futures as cf,sys
ROOT=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
F=os.path.join(ROOT,'crates/mlirformat/tests/fixtures/custom')
O=sys.argv[1]; M=os.path.expanduser('~/llvm-project/build-mlir/bin/mlir-opt')
OP=re.compile(r'^\s*(?:%[\w#:, %]+=\s*)?"?([a-z_]+\.[a-z_.]+|return)\b')
def ops(t): return sum(1 for l in t.splitlines() if OP.match(l))
MODES={'rt':[],'canonicalize':['--canonicalize'],'cse':['--cse']}
def run(job):
    f,m=job; p=os.path.join(F,f)
    try:
        a=subprocess.run([O,'--split-input-file',*MODES[m],p],capture_output=True,timeout=60)
        if a.returncode: return m,'opt 读不进 / 不支持'
        b=subprocess.run([M,'--split-input-file',*MODES[m],p],capture_output=True,timeout=60)
        if b.returncode: return m,'mlir-opt 失败'
    except subprocess.TimeoutExpired: return m,'超时'
    x=a.stdout.decode(errors='replace'); y=b.stdout.decode(errors='replace')
    if [l for l in x.splitlines() if l.strip()]==[l for l in y.splitlines() if l.strip()]: return m,'逐字一致'
    nx,ny=ops(x),ops(y)
    if nx>ny: return m,'不一致：opt 剩下的 op 更多'
    if nx<ny: return m,'不一致：opt 剩下的 op 更少'
    return m,'不一致：op 数相同'
jobs=[(f,m) for f in sorted(os.listdir(F)) for m in MODES]
with cf.ThreadPoolExecutor(12) as ex: res=list(ex.map(run,jobs))
for m in MODES:
    c=collections.Counter(r for mm,r in res if mm==m)
    print(m, dict(sorted(c.items())))
