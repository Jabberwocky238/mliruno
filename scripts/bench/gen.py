#!/usr/bin/env python3
"""生成 bench 用的大 IR：func + arith + scf + memref，带大量可规范化 / 可 CSE 的冗余。

用法：gen.py <函数个数> <每个函数的算术 op 数> > out.mlir
"""
import sys

OPS = ["arith.addi", "arith.muli", "arith.xori", "arith.subi", "arith.andi", "arith.ori"]


def func(i, k, out):
    w = out.write
    w(f"  func.func @f{i}(%a: i64, %b: i64, %m: memref<?xi64>) -> i64 {{\n")
    w("    %c0 = arith.constant 0 : index\n    %c1 = arith.constant 1 : index\n    %c16 = arith.constant 16 : index\n")
    vals = ["%a", "%b"]
    for j in range(k):
        r = (i * 31 + j * 17) % 7
        if r == 0:
            # 重复常量（CSE / 规范化合并）
            w(f"    %k{j} = arith.constant {j % 5} : i64\n")
            vals.append(f"%k{j}")
            continue
        if r == 1:
            # x + 0、x * 1（规范化消掉）
            w(f"    %z{j} = arith.constant 0 : i64\n    %v{j} = arith.addi {vals[-1]}, %z{j} : i64\n")
        elif r == 2:
            # 与前一条相同的表达式（CSE）
            x, y = vals[-2], vals[-3] if len(vals) > 2 else vals[-1]
            w(f"    %d{j} = arith.addi {x}, {y} : i64\n    %v{j} = arith.addi {x}, {y} : i64\n")
        else:
            op = OPS[(i + j) % len(OPS)]
            x, y = vals[-1], vals[(j * 7) % len(vals)]
            w(f"    %v{j} = {op} {x}, {y} : i64\n")
        vals.append(f"%v{j}")
    w(f"    %r = scf.for %iv = %c0 to %c16 step %c1 iter_args(%acc = {vals[-1]}) -> (i64) {{\n")
    w("      %x = memref.load %m[%iv] : memref<?xi64>\n")
    w("      %one = arith.constant 1 : i64\n      %y = arith.muli %x, %one : i64\n")
    w("      %s = arith.addi %acc, %y : i64\n      scf.yield %s : i64\n    }\n")
    w("    return %r : i64\n  }\n")


def main():
    n, k = int(sys.argv[1]), int(sys.argv[2])
    out = sys.stdout
    out.write("module {\n")
    for i in range(n):
        func(i, k, out)
    out.write("}\n")


main()
