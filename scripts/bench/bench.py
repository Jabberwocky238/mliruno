#!/usr/bin/env python3
"""The whole mliruno system, timed against the tools it stands in for.

    scripts/bench/bench.py [suite ...] [--quick] [--reps N] [--threads 1|N] [--compare RUN.json]

Every suite runs the `mlirpass` command line (target/release/mlirpass, or $MLIRPASS) and its
reference on the same input, one process at a time, best wall time of --reps runs, and records
each one's peak memory and whether the two printed the same thing:

    startup   an empty module read and printed: what every other number carries
    format    tests/corpus/upstream/*.mlir read and printed back, custom and generic
              (mlir-opt --split-input-file)
    bytecode  tests/bytecode/fixtures: text written as MLIR bytecode and bytecode read back
              (mlir-opt --emit-bytecode)
    pass      crates/mlirpass/tests/fixtures: every kept RUN line of upstream's tests, its own
              arguments (mlir-opt; the output compared with its .generic.mlir)
    codegen   tests/e2e as LLVM IR (clang -O0 -emit-llvm) to an object file at O0..O3
              (clang -c on the same .ll; the objects' __TEXT sizes too)
    run       those objects linked and run, against clang's at the same level (output compared
              with tests/e2e/expected)
    speed     scripts/bench/programs/*.c (compute kernels that run a while) built two ways and
              timed: `backend` gives mlirpass and clang the same clang -O2 IR (mlirllvm's code
              generation against LLVM's), `pipeline` clang -O0's (mlirpass's optimizer too); both
              compiled at -O2 (--speed-level), the output compared with clang's
    scale     made-up inputs large enough that startup does not count (--scale N functions):
              an MLIR module (func / scf / arith / memref) printed, canonicalized, lowered to
              the llvm dialect, written and read as bytecode; a C program's LLVM IR compiled
              at each level, and the program run (the speed of the code mlirpass makes)

With no suite named, all of them. The run lands in target/bench/<time>.json (and .md, the
summary printed); --compare names an earlier one and reports what got slower or faster. The
binary is whatever is built: this script never builds, so a tree mid-edit still benches the last
good build (its mtime and the tree's HEAD are in the record).

Tools: $MLIRPASS, $MLIR_OPT (default ~/llvm-project/build-mlir/bin/mlir-opt, then PATH), $CLANG.
"""

import argparse
import json
import math
import os
import platform
import random
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "tests/corpus"
FIXTURES = ROOT / "crates/mlirpass/tests/fixtures"
BYTECODE = ROOT / "tests/bytecode/fixtures"
E2E = ROOT / "tests/e2e"
PROGRAMS = ROOT / "scripts/bench/programs"
OUT = ROOT / "target/bench"
SUITES = ("startup", "format", "bytecode", "pass", "codegen", "run", "speed", "scale")


class Tools:
    def __init__(self):
        mlir_opt = Path.home() / "llvm-project/build-mlir/bin/mlir-opt"
        self.mlirpass = os.environ.get("MLIRPASS") or str(ROOT / "target/release/mlirpass")
        self.mlir_opt = os.environ.get("MLIR_OPT") or (str(mlir_opt) if mlir_opt.exists() else shutil.which("mlir-opt"))
        self.clang = os.environ.get("CLANG") or shutil.which("clang")
        machine = platform.machine()
        if sys.platform == "darwin":
            self.target = "macho-arm64" if machine == "arm64" else "macho-x86_64"
            self.triple = {"macho-arm64": "arm64-apple-macosx14.0", "macho-x86_64": "x86_64-apple-macosx14.0"}[self.target]
            self.cc = [self.clang, "-arch", "arm64" if machine == "arm64" else "x86_64", "-mmacosx-version-min=14.0"]
        else:
            self.target = {"aarch64": "elf-aarch64", "x86_64": "elf-x86_64"}.get(machine, machine)
            self.triple = {"elf-aarch64": "aarch64-linux-gnu", "elf-x86_64": "x86_64-linux-gnu"}.get(self.target, machine)
            self.cc = [self.clang]

    def check(self, suites):
        need = {"mlirpass": self.mlirpass}
        if {"format", "bytecode", "pass"} & set(suites):
            need["mlir-opt"] = self.mlir_opt
        if {"codegen", "run"} & set(suites):
            need["clang"] = self.clang
        missing = [k for k, v in need.items() if not v or not Path(v).exists()]
        if missing:
            sys.exit(f"bench: no {', '.join(missing)} (set $MLIRPASS / $MLIR_OPT / $CLANG)")

    def describe(self):
        mp = Path(self.mlirpass)
        head = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
        dirty = subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain", "--untracked-files=no"], capture_output=True, text=True).stdout.strip() != ""
        return {
            "mlirpass": str(mp),
            "mlirpass_mtime": time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(mp.stat().st_mtime)),
            "mlirpass_bytes": mp.stat().st_size,
            "head": head + ("+dirty" if dirty else ""),
            "mlir_opt": self.mlir_opt,
            "clang": self.clang,
            "host": f"{platform.system()} {platform.machine()} {os.cpu_count()} cpus",
        }


class Proc:
    """One process timed: wall seconds, user + sys seconds, peak resident bytes, its output."""

    def __init__(self, cmd, timeout, stdout=None):
        self.cmd = [str(c) for c in cmd]
        self.timeout = timeout
        self.stdout = stdout

    def run(self):
        with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
            sink = open(self.stdout, "wb") if self.stdout else out
            t = time.perf_counter()
            p = subprocess.Popen(self.cmd, stdin=subprocess.DEVNULL, stdout=sink, stderr=err)
            killed = []
            timer = threading.Timer(self.timeout, lambda: (killed.append(1), os.kill(p.pid, signal.SIGKILL)))
            timer.start()
            _, status, ru = os.wait4(p.pid, 0)
            wall = time.perf_counter() - t
            timer.cancel()
            p.returncode = os.waitstatus_to_exitcode(status)
            if self.stdout:
                sink.close()
            out.seek(0)
            err.seek(0)
            rss = ru.ru_maxrss if sys.platform == "darwin" else ru.ru_maxrss * 1024
            return {
                "ok": p.returncode == 0 and not killed,
                "code": "timeout" if killed else p.returncode,
                "wall": wall,
                "cpu": ru.ru_utime + ru.ru_stime,
                "rss": rss,
                "out": out.read(),
                "err": err.read().decode(errors="replace").strip().splitlines()[:1],
            }

    def best(self, reps):
        """The fastest of `reps` runs; a failing first run is not repeated."""
        best = None
        for _ in range(reps):
            r = self.run()
            if best is None or (r["ok"] and r["wall"] < best["wall"]):
                best = r if r["ok"] or best is None else best
            if not r["ok"]:
                break
        return best


class Bench:
    def __init__(self, args, tools):
        self.args = args
        self.tools = tools
        self.records = []
        self.work = OUT / "work"
        shutil.rmtree(self.work, ignore_errors=True)
        self.work.mkdir(parents=True)
        self.threads = [] if args.threads != 1 else ["--mlir-disable-threading"]

    # --- shared -------------------------------------------------------------------------------

    def sample(self, items):
        items = sorted(items)
        if self.args.only:
            items = [i for i in items if re.search(self.args.only, str(i))]
        if self.args.quick:
            step = max(1, len(items) // self.args.quick)
            items = items[::step][: self.args.quick]
        return items

    def record(self, suite, item, variant, mine, ref, same=None, extra=None):
        rec = {"suite": suite, "item": item, "variant": variant, "same": same}
        for who, r in (("mlirpass", mine), ("ref", ref)):
            rec[who] = None if r is None else {k: r[k] for k in ("ok", "code", "wall", "cpu", "rss")} | ({"err": r["err"][0]} if r["err"] and not r["ok"] else {})
        if extra:
            rec |= extra
        self.records.append(rec)
        if self.args.verbose:
            m, f = rec["mlirpass"], rec["ref"]
            print(f"  {suite:<8} {variant:<8} {item:<72} {ms(m)} {ms(f)} {same}", flush=True)

    def progress(self, suite, i, n):
        if not self.args.verbose and sys.stderr.isatty():
            print(f"\r{suite}: {i}/{n}", end="", file=sys.stderr, flush=True)
            if i == n:
                print("\r" + " " * 40 + "\r", end="", file=sys.stderr, flush=True)

    def time(self, cmd, stdout=None):
        return Proc(cmd, self.args.timeout, stdout).best(self.args.reps)

    # --- suites -------------------------------------------------------------------------------

    def startup(self):
        empty = self.work / "empty.mlir"
        empty.write_text("")
        t = self.tools
        common = [empty, *self.threads, "-o", "/dev/null"]
        # more runs than the rest: it is small, and every other ratio is read against it
        best = lambda cmd: Proc(cmd, self.args.timeout).best(max(5, self.args.reps))
        self.record("startup", "empty", "mlir", best([t.mlirpass, *common]), best([t.mlir_opt, *common]))
        if t.clang:
            ll = self.work / "empty.ll"
            ll.write_text("")
            self.record("startup", "empty", "obj", best([t.mlirpass, ll, "--emit=obj", f"--target={t.triple}", "-o", "/dev/null"]), best([*t.cc, "-c", "-x", "ir", ll, "-o", "/dev/null"]))

    def format(self):
        files = self.sample((CORPUS / "upstream").glob("*.mlir"))
        t = self.tools
        for i, f in enumerate(files, 1):
            self.progress("format", i, len(files))
            for variant, flags in (("custom", []), ("generic", ["--mlir-print-op-generic"])):
                common = [f, "--split-input-file", "--allow-unregistered-dialect", *flags, *self.threads, "-o", "/dev/null"]
                mine = self.time([t.mlirpass, *common])
                ref = self.time([t.mlir_opt, *common])
                self.record("format", f.stem, variant, mine, ref, extra={"bytes": f.stat().st_size})

    def bytecode(self):
        ins = self.sample(BYTECODE.glob("*.in.mlir"))
        t = self.tools
        for i, f in enumerate(ins, 1):
            self.progress("bytecode", i, len(ins))
            stem = f.name.removesuffix(".in.mlir")
            bc = BYTECODE / f"{stem}.mlirbc"
            a, b = self.work / "a.mlirbc", self.work / "b.mlirbc"
            mine = self.time([t.mlirpass, f, "--emit=mlirbc", *self.threads, "-o", a])
            ref = self.time([t.mlir_opt, f, "--emit-bytecode", *self.threads, "-o", b])
            same = mine["ok"] and ref["ok"] and a.read_bytes() == b.read_bytes()
            self.record("bytecode", stem, "write", mine, ref, same, {"bytes": f.stat().st_size})
            if bc.exists():
                common = [bc, "--mlir-print-op-generic", *self.threads, "-o", "/dev/null"]
                self.record("bytecode", stem, "read", self.time([t.mlirpass, *common]), self.time([t.mlir_opt, *common]), extra={"bytes": bc.stat().st_size})

    def passes(self):
        runs = self.sample(p.name.removesuffix(".args") for p in FIXTURES.glob("*.args"))
        t = self.tools
        for i, stem in enumerate(runs, 1):
            self.progress("pass", i, len(runs))
            args = [a for a in (FIXTURES / f"{stem}.args").read_text().splitlines() if a]
            src = FIXTURES / f"{stem}.in.mlir"
            if not src.exists():
                name = stem.rsplit(".", 1)[0]
                src = CORPUS / "generic" / f"{name.removeprefix('Dialect__')}.mlir"
            want = FIXTURES / f"{stem}.generic.mlir"
            mine_out, ref_out = self.work / "a.mlir", self.work / "b.mlir"
            common = [src, *args, "--mlir-print-op-generic", *self.threads]
            mine = self.time([t.mlirpass, *common, "-o", mine_out])
            ref = self.time([t.mlir_opt, *common, "-o", ref_out])
            same = None
            if mine["ok"] and want.exists():
                same = anon(mine_out.read_text(errors="replace")) == anon(want.read_text(errors="replace"))
            pipeline = " ".join(a for a in args if a.startswith(("-p", "--pass-pipeline", "-")) and not a.startswith("--split"))
            self.record("pass", stem, "run", mine, ref, same, {"bytes": src.stat().st_size, "args": pipeline})

    def lls(self):
        """The e2e programs as LLVM IR for this host: m3's, or clang's made here."""
        t = self.tools
        have = ROOT / "target/accept/m3/ll" / t.target
        out = {}
        for line in programs():
            prog, srcs = line[0], line[1:]
            if prog == "exceptions" or skipped(t.target, prog):
                continue
            lls = []
            for s in srcs:
                base = Path(s).stem
                ll = have / f"{prog}.{base}.ll"
                if not ll.exists():
                    ll = self.work / "ll" / f"{prog}.{base}.ll"
                    ll.parent.mkdir(exist_ok=True)
                    subprocess.run([*t.cc, "-S", "-emit-llvm", "-O0", "-w", "-Xclang", "-disable-O0-optnone", E2E / s, "-o", ll], check=True)
                lls.append(ll)
            out[prog] = lls
        return out

    def codegen(self):
        t = self.tools
        progs = self.lls()
        names = self.sample(progs)
        for i, prog in enumerate(names, 1):
            self.progress("codegen", i, len(names))
            for o in self.args.levels:
                for ll in progs[prog]:
                    a = self.obj(prog, ll, o, "mlirpass")
                    b = self.obj(prog, ll, o, "clang")
                    mine = self.time([t.mlirpass, ll, "--emit=obj", f"--target={t.triple}", f"-O{o}", *self.threads, "-o", a])
                    ref = self.time([*t.cc, "-c", "-w", f"-O{o}", ll, "-o", b])
                    sizes = {"text_mlirpass": text_size(a) if mine["ok"] else None, "text_ref": text_size(b) if ref["ok"] else None}
                    self.record("codegen", ll.stem, f"O{o}", mine, ref, extra=sizes)

    def speed(self):
        t = self.tools
        d = self.work / "speed"
        d.mkdir(exist_ok=True)
        o = self.args.speed_level
        progs = self.sample(PROGRAMS.glob("*.c"))
        for i, c in enumerate(progs, 1):
            self.progress("speed", i, len(progs))
            for variant, flags in (("backend", ["-O2"]), ("pipeline", ["-O0", "-Xclang", "-disable-O0-optnone"])):
                ll = d / f"{c.stem}.{variant}.ll"
                if subprocess.run([*t.cc, "-S", "-emit-llvm", "-w", *flags, c, "-o", ll]).returncode != 0:
                    continue
                runs = {}
                for who in ("mlirpass", "clang"):
                    obj, exe = d / f"{c.stem}.{variant}.{who}.o", d / f"{c.stem}.{variant}.{who}"
                    cmd = [t.mlirpass, ll, "--emit=obj", f"--target={t.triple}", f"-O{o}", "-o", obj] if who == "mlirpass" else [*t.cc, "-c", "-w", f"-O{o}", ll, "-o", obj]
                    built = subprocess.run(cmd, stderr=subprocess.PIPE, text=True)
                    if built.returncode == 0 and subprocess.run([*t.cc, obj, "-lm", "-o", exe], stderr=subprocess.DEVNULL).returncode == 0:
                        Proc([exe], self.args.timeout).run()  # the first run of a new binary pays for its signature check
                        runs[who] = Proc([exe], self.args.timeout).best(self.args.reps)
                    else:
                        err = (built.stderr or "did not link").strip().splitlines()
                        runs[who] = {"ok": False, "code": "build", "wall": 0, "cpu": 0, "rss": 0, "out": b"", "err": err[-1:] or ["failed"]}
                same = runs["mlirpass"]["ok"] and runs["clang"]["ok"] and runs["mlirpass"]["out"] == runs["clang"]["out"]
                self.record("speed", c.stem, variant, runs["mlirpass"], runs["clang"], same)

    def scale(self):
        t = self.tools
        n = self.args.scale
        d = self.work / "scale"
        d.mkdir(exist_ok=True)
        src = d / f"mlir{n}.mlir"
        src.write_text(gen_mlir(n))
        size = {"bytes": src.stat().st_size}
        item = f"mlir{n}"
        lower = "builtin.module(func.func(convert-scf-to-cf),finalize-memref-to-llvm,convert-func-to-llvm,convert-arith-to-llvm,convert-cf-to-llvm,reconcile-unrealized-casts)"
        for variant, flags in (("print", []), ("generic", ["--mlir-print-op-generic"]), ("canon-cse", ["-p=builtin.module(canonicalize,cse)"]), ("to-llvm", [f"-p={lower}"])):
            a, b = d / "a.mlir", d / "b.mlir"
            common = [src, *flags, *self.threads]
            mine, ref = self.time([t.mlirpass, *common, "-o", a]), self.time([t.mlir_opt, *common, "-o", b])
            same = None
            if mine["ok"] and ref["ok"] and flags:
                # what mlir-opt printed, read and printed back by mlirpass the same way
                c = d / "c.mlir"
                subprocess.run([t.mlirpass, b, *(f for f in flags if not f.startswith("-p")), "-o", c], stderr=subprocess.DEVNULL)
                same = c.exists() and anon(c.read_text()) == anon(a.read_text())
            self.record("scale", item, variant, mine, ref, same, size)
        a, b = d / "a.mlirbc", d / "b.mlirbc"
        mine = self.time([t.mlirpass, src, "--emit=mlirbc", *self.threads, "-o", a])
        ref = self.time([t.mlir_opt, src, "--emit-bytecode", *self.threads, "-o", b])
        self.record("scale", item, "bc-write", mine, ref, mine["ok"] and ref["ok"] and a.read_bytes() == b.read_bytes(), size)
        if b.exists():
            common = [b, "--mlir-print-op-generic", *self.threads, "-o", "/dev/null"]
            self.record("scale", item, "bc-read", self.time([t.mlirpass, *common]), self.time([t.mlir_opt, *common]), extra={"bytes": b.stat().st_size})
        if not t.clang:
            return
        c = d / f"c{n}.c"
        c.write_text(gen_c(n // 5, self.args.rounds))
        ll = d / f"c{n}.ll"
        subprocess.run([*t.cc, "-S", "-emit-llvm", "-O0", "-w", "-Xclang", "-disable-O0-optnone", c, "-o", ll], check=True)
        item = f"c{n // 5}"
        for o in self.args.levels:
            a, b = d / f"mlirpass.O{o}.o", d / f"clang.O{o}.o"
            mine = self.time([t.mlirpass, ll, "--emit=obj", f"--target={t.triple}", f"-O{o}", *self.threads, "-o", a])
            ref = self.time([*t.cc, "-c", "-w", f"-O{o}", ll, "-o", b])
            sizes = {"bytes": ll.stat().st_size, "text_mlirpass": text_size(a) if mine["ok"] else None, "text_ref": text_size(b) if ref["ok"] else None}
            self.record("scale", item, f"obj-O{o}", mine, ref, extra=sizes)
            runs = {}
            for who, obj in (("mlirpass", a), ("clang", b)):
                exe = d / f"{who}.O{o}"
                if obj.exists() and subprocess.run([*t.cc, obj, "-o", exe], stderr=subprocess.DEVNULL).returncode == 0:
                    Proc([exe], self.args.timeout).run()  # the first run of a new binary pays for its signature check
                    runs[who] = Proc([exe], self.args.timeout).best(self.args.reps)
                else:
                    runs[who] = {"ok": False, "code": "build", "wall": 0, "cpu": 0, "rss": 0, "out": b"", "err": ["did not build or link"]}
            same = runs["mlirpass"]["ok"] and runs["clang"]["ok"] and runs["mlirpass"]["out"] == runs["clang"]["out"]
            self.record("scale", item, f"run-O{o}", runs["mlirpass"], runs["clang"], same)

    def obj(self, prog, ll, o, who):
        d = self.work / "obj" / f"{who}.O{o}"
        d.mkdir(parents=True, exist_ok=True)
        return d / f"{ll.stem}.o"

    def run(self):
        t = self.tools
        progs = self.lls()
        names = self.sample(progs)
        for i, prog in enumerate(names, 1):
            self.progress("run", i, len(names))
            want = E2E / "expected" / f"{prog}.{t.target}.out"
            for o in self.args.levels:
                exes = {}
                for who in ("mlirpass", "clang"):
                    objs = [self.obj(prog, ll, o, who) for ll in progs[prog]]
                    for ll, obj in zip(progs[prog], objs):
                        if not obj.exists():
                            cmd = [t.mlirpass, ll, "--emit=obj", f"--target={t.triple}", f"-O{o}", "-o", obj] if who == "mlirpass" else [*t.cc, "-c", "-w", f"-O{o}", ll, "-o", obj]
                            subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                    exe = self.work / "exe" / f"{prog}.{who}.O{o}"
                    exe.parent.mkdir(exist_ok=True)
                    linked = all(o_.exists() for o_ in objs) and subprocess.run([*t.cc, "-w", *objs, "-o", exe], stderr=subprocess.DEVNULL).returncode == 0
                    exes[who] = exe if linked else None
                res = {}
                for who, exe in exes.items():
                    if exe is None:
                        res[who] = {"ok": False, "code": "build", "wall": 0, "cpu": 0, "rss": 0, "out": b"", "err": [f"{who} objects did not build or link"]}
                        continue
                    Proc([exe], self.args.timeout).run()  # the first run of a new binary pays for its signature check
                    r = Proc([exe], self.args.timeout).best(self.args.reps)
                    # the program's exit status is part of what it prints (tests/e2e/expected)
                    r["printed"] = r["out"] + f"exit={r['code']}\n".encode()
                    r["ok"] = r["code"] != "timeout"
                    res[who] = r
                same = None
                if want.exists() and res["mlirpass"]["ok"] and "printed" in res["mlirpass"]:
                    same = res["mlirpass"]["printed"] == want.read_bytes()
                self.record("run", prog, f"O{o}", res["mlirpass"], res["clang"], same)


# --- helpers ----------------------------------------------------------------------------------


def gen_mlir(funcs, seed=1):
    """`funcs` functions of an scf.for over arith and memref ops, about 1.3 kB each."""
    r = random.Random(seed)
    out = ["module {"]
    for f in range(funcs):
        out.append(f"  func.func @f{f}(%a: i32, %b: i32, %m: memref<64xi32>) -> i32 {{")
        out.append("    %c0 = arith.constant 0 : index\n    %c1 = arith.constant 1 : index\n    %c64 = arith.constant 64 : index")
        out.append("    %r = scf.for %i = %c0 to %c64 step %c1 iter_args(%acc = %a) -> (i32) {")
        vals = ["%acc", "%b"]
        for k in range(r.randint(8, 24)):
            x, y = r.choice(vals), r.choice(vals)
            out.append(f"      %v{k} = arith.{r.choice(['addi', 'muli', 'subi', 'xori', 'andi', 'ori'])} {x}, {y} : i32")
            vals.append(f"%v{k}")
            if r.random() < 0.2:
                out.append(f"      %l{k} = memref.load %m[%i] : memref<64xi32>")
                vals.append(f"%l{k}")
            if r.random() < 0.15:
                out.append(f"      %p{k} = arith.cmpi slt, {r.choice(vals)}, {r.choice(vals)} : i32")
                out.append(f"      %s{k} = arith.select %p{k}, {r.choice(vals)}, {r.choice(vals)} : i32")
                vals.append(f"%s{k}")
        out.append(f"      memref.store {vals[-1]}, %m[%i] : memref<64xi32>")
        out.append(f"      scf.yield {vals[-1]} : i32\n    }}")
        out.append("    return %r : i32\n  }")
    out.append("}")
    return "\n".join(out) + "\n"


def gen_c(funcs, rounds, seed=1):
    """`funcs` loops of unsigned arithmetic over a shared buffer, all called `rounds` times; the
    program prints a hash of what they returned."""
    r = random.Random(seed)
    out = ["#include <stdio.h>", "#include <stdint.h>", "static uint32_t buf[256];"]
    for f in range(funcs):
        out.append(f"__attribute__((noinline)) uint32_t f{f}(uint32_t a, uint32_t b) {{")
        out.append(f"  uint32_t acc = a;\n  for (int i = 0; i < {r.choice([8, 16, 32])}; i++) {{")
        vs = ["acc", "b", "(uint32_t)i", "buf[(i + a) & 255]"]
        for k in range(r.randint(4, 12)):
            x, y = r.choice(vs), r.choice(vs)
            e = r.choice([f"{x} + {y}", f"{x} * {y}", f"{x} ^ ({y} >> 3)", f"({x} << 1) | ({y} & 7)", f"{x} < {y} ? {x} - {y} : {y} - {x}"])
            out.append(f"    uint32_t t{k} = {e};")
            vs.append(f"t{k}")
        out.append(f"    buf[(acc ^ i) & 255] += {vs[-1]};\n    acc = {vs[-1]} ^ (acc >> 5);\n  }}\n  return acc;\n}}")
    out.append(f"int main(void) {{\n  uint32_t h = 2166136261u;\n  for (int r = 0; r < {rounds}; r++) {{")
    out += [f"    h = (h ^ f{f}(h, (uint32_t)r)) * 16777619u;" for f in range(funcs)]
    out.append('  }\n  printf("%08x\\n", h);\n  return 0;\n}')
    return "\n".join(out) + "\n"


def programs():
    """tests/e2e's programs and their sources, as scripts/accept/lib.sh `programs` lists them."""
    out = [[f.stem, f"c/{f.name}"] for f in sorted((E2E / "c").glob("*.c"))]
    out.append(["exceptions", "cpp/exceptions.cpp"])
    out.append(["multi", "multi/main.c", "multi/helper.c"])
    return out


def skipped(target, prog):
    for line in (E2E / "skip.txt").read_text().splitlines():
        p = line.split()
        if len(p) >= 2 and not line.startswith("#") and p[0] in (target, "*") and p[1] == prog:
            return True
    return False


def text_size(obj):
    r = subprocess.run(["size", obj], capture_output=True, text=True)
    lines = r.stdout.splitlines()
    try:
        return int(lines[1].split()[0])
    except (IndexError, ValueError):
        return None


def anon(s):
    """Value and block names dropped (`%x` -> `%_`), as mlirpass's tests compare."""
    return re.sub(r"([%^])[A-Za-z0-9_$.\-]+", r"\1_", s)


def ms(r):
    if r is None:
        return f"{'-':>9}"
    return f"{r['wall'] * 1e3:9.1f}" if r["ok"] else f"{'FAIL':>9}"


def geomean(xs):
    xs = [x for x in xs if x and x > 0]
    return math.exp(sum(math.log(x) for x in xs) / len(xs)) if xs else None


def pct(x):
    return "-" if x is None else f"{x:.0%}"


def ratio(x):
    return "-" if x is None else f"{x:.2f}x"


# --- report -----------------------------------------------------------------------------------


def startups(records):
    """(mlirpass, reference) startup seconds for the mlir-opt suites and the clang ones."""
    got = {r["variant"]: (r["mlirpass"]["wall"], r["ref"]["wall"]) for r in records if r["suite"] == "startup" and r["mlirpass"]["ok"] and r["ref"]["ok"]}
    return {"mlir": got.get("mlir"), "obj": got.get("obj")}


def net(r, base):
    """mlirpass / reference with each one's startup taken off; None when either has under 1 ms
    left (the item is all startup)."""
    if base is None:
        return None
    a, b = r["mlirpass"]["wall"] - base[0], r["ref"]["wall"] - base[1]
    return a / b if a > 1e-3 and b > 1e-3 else None


def summarize(records):
    """One row per suite and variant: how many ran, how many mlirpass failed where the reference
    did not, how many printed the same, and mlirpass / reference over the items both ran."""
    groups = {}
    for r in records:
        groups.setdefault((r["suite"], r["variant"]), []).append(r)
    rows = []
    base = startups(records)
    for (suite, variant), rs in groups.items():
        # which startup a run carries: mlirpass and mlir-opt reading MLIR, or both compiling LLVM IR;
        # none for the programs mlirpass made, nor for the startup row itself
        if suite in ("startup", "run", "speed") or variant.startswith("run-"):
            start = None
        else:
            start = base["obj" if suite == "codegen" or variant.startswith("obj-") else "mlir"]
        both = [r for r in rs if r["mlirpass"]["ok"] and r["ref"]["ok"]]
        judged = [r for r in rs if r["same"] is not None]
        row = {
            "suite": suite,
            "variant": variant,
            "n": len(rs),
            "both": len(both),
            "mine_fail": sum(1 for r in rs if not r["mlirpass"]["ok"] and r["ref"]["ok"]),
            "ref_fail": sum(1 for r in rs if not r["ref"]["ok"]),
            "same": (sum(1 for r in judged if r["same"]) / len(judged)) if judged else None,
            "wall": geomean([r["mlirpass"]["wall"] / r["ref"]["wall"] for r in both if r["ref"]["wall"]]),
            "net": geomean([net(r, start) for r in both]),
            "net_n": sum(1 for r in both if net(r, start) is not None),
            "total_mine": sum(r["mlirpass"]["wall"] for r in both),
            "total_ref": sum(r["ref"]["wall"] for r in both),
            "rss": geomean([r["mlirpass"]["rss"] / r["ref"]["rss"] for r in both if r["ref"]["rss"]]),
        }
        if suite == "codegen":
            sized = [r for r in both if r.get("text_mlirpass") and r.get("text_ref")]
            row["text"] = geomean([r["text_mlirpass"] / r["text_ref"] for r in sized])
        rows.append(row)
    return rows


def report(meta, records, compare):
    lines = [f"# mliruno bench {meta['when']}", ""]
    lines.append(f"mlirpass `{meta['tools']['mlirpass']}` built {meta['tools']['mlirpass_mtime']}, tree {meta['tools']['head']}; {meta['tools']['host']}; best of {meta['reps']}, {'1 thread' if meta['threads'] == 1 else 'all threads'}")
    lines.append("")
    lines.append("Ratios are mlirpass / reference (geometric mean over the items both ran); below 1 is mlirpass faster or smaller.")
    lines.append("")
    lines.append("`time` is the whole process; `beyond startup` takes each tool's own startup (the startup row) off first, over the items where both have a millisecond left (how many: in brackets).")
    lines.append("")
    lines.append("| suite | variant | items | both ran | mlirpass failed | ref failed | same output | time | beyond startup | total ms (mlirpass / ref) | peak memory | __TEXT |")
    lines.append("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for r in summarize(records):
        lines.append(
            f"| {r['suite']} | {r['variant']} | {r['n']} | {r['both']} | {r['mine_fail']} | {r['ref_fail']} | {pct(r['same'])} | {ratio(r['wall'])} | {ratio(r['net'])} ({r['net_n']}) "
            f"| {r['total_mine'] * 1e3:.0f} / {r['total_ref'] * 1e3:.0f} | {ratio(r['rss'])} | {ratio(r.get('text'))} |"
        )
    # Where mlirpass is furthest behind, per suite: the items to look at first.
    lines += ["", "## Slowest against the reference", ""]
    for suite in SUITES:
        rs = [r for r in records if r["suite"] == suite and r["mlirpass"]["ok"] and r["ref"]["ok"] and r["ref"]["wall"] > 0]
        rs.sort(key=lambda r: r["mlirpass"]["wall"] / r["ref"]["wall"], reverse=True)
        for r in rs[:5]:
            lines.append(f"- {suite} {r['variant']} `{r['item']}`: {r['mlirpass']['wall'] * 1e3:.1f} ms vs {r['ref']['wall'] * 1e3:.1f} ms ({r['mlirpass']['wall'] / r['ref']['wall']:.1f}x)")
    if compare:
        lines += ["", f"## Against {compare['path']}", ""]
        lines += against(compare["records"], records)
    return "\n".join(lines) + "\n"


def against(old, new):
    """mlirpass now / mlirpass then, over the items both runs timed; and what began or stopped failing."""
    key = lambda r: (r["suite"], r["variant"], r["item"])
    then = {key(r): r for r in old}
    out = ["| suite | variant | items | time now / then | peak memory now / then |", "|---|---|---:|---:|---:|"]
    groups = {}
    broke, fixed, moved = [], [], []
    for r in new:
        o = then.get(key(r))
        if o is None:
            continue
        a, b = o["mlirpass"], r["mlirpass"]
        if a["ok"] and not b["ok"]:
            broke.append(key(r))
        elif b["ok"] and not a["ok"]:
            fixed.append(key(r))
        elif a["ok"] and b["ok"] and a["wall"] > 0:
            groups.setdefault(key(r)[:2], []).append((b["wall"] / a["wall"], b["rss"] / a["rss"] if a["rss"] else None))
            if b["wall"] > 0.005 and b["wall"] / a["wall"] > 1.25:
                moved.append((b["wall"] / a["wall"], key(r), a["wall"], b["wall"]))
    for (suite, variant), xs in groups.items():
        out.append(f"| {suite} | {variant} | {len(xs)} | {ratio(geomean([x for x, _ in xs]))} | {ratio(geomean([y for _, y in xs]))} |")
    for name, ks in (("Now failing", broke), ("Now passing", fixed)):
        if ks:
            out += ["", f"{name} ({len(ks)}):", ""] + [f"- {s} {v} `{i}`" for s, v, i in ks[:30]]
    if moved:
        moved.sort(reverse=True)
        out += ["", "Slower by a quarter or more (over 5 ms):", ""]
        out += [f"- {s} {v} `{i}`: {a * 1e3:.1f} -> {b * 1e3:.1f} ms" for _, (s, v, i), a, b in moved[:20]]
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("suites", nargs="*", choices=SUITES, help="the suites to run (all by default)")
    ap.add_argument("--reps", type=int, default=3, help="runs of each command, the fastest kept (3)")
    ap.add_argument("--quick", type=int, nargs="?", const=40, default=0, help="only N items of each suite, spread over it (40)")
    ap.add_argument("--only", help="only items whose name matches this regex")
    ap.add_argument("--threads", type=int, default=0, help="1: both tools on one thread (--mlir-disable-threading)")
    ap.add_argument("--levels", default="0,2", help="codegen / run optimization levels (0,2; all: 0,1,2,3)")
    ap.add_argument("--speed-level", type=int, default=2, help="speed: the level both compilers build at (2)")
    ap.add_argument("--scale", type=int, default=2000, help="scale: functions in the MLIR module (2000, 2.6 MB); the C program has a fifth")
    ap.add_argument("--rounds", type=int, default=10000, help="scale: times the C program calls each function (10000)")
    ap.add_argument("--timeout", type=float, default=120, help="seconds one process may take (120)")
    ap.add_argument("--compare", help="an earlier run's .json, or `last` for the newest in target/bench")
    ap.add_argument("--name", help="a name for this run's files (default: the time)")
    ap.add_argument("-v", "--verbose", action="store_true", help="print every item")
    args = ap.parse_args()
    suites = args.suites or list(SUITES)
    args.levels = [int(x) for x in ("0,1,2,3" if args.levels == "all" else args.levels).split(",")]

    tools = Tools()
    tools.check(suites)
    OUT.mkdir(parents=True, exist_ok=True)
    compare = None
    if args.compare:
        path = Path(args.compare)
        if args.compare == "last":
            runs = sorted(OUT.glob("*.json"), key=lambda p: p.stat().st_mtime)
            path = runs[-1] if runs else None
        if path is None or not path.exists():
            sys.exit(f"bench: no earlier run {args.compare}")
        compare = {"path": str(path), "records": json.loads(path.read_text())["records"]}

    bench = Bench(args, tools)
    when = time.strftime("%Y-%m-%d %H:%M:%S")
    for s in suites:
        t = time.perf_counter()
        {"startup": bench.startup, "format": bench.format, "bytecode": bench.bytecode, "pass": bench.passes, "codegen": bench.codegen, "run": bench.run, "speed": bench.speed, "scale": bench.scale}[s]()
        print(f"{s}: {time.perf_counter() - t:.0f} s", file=sys.stderr)

    meta = {"when": when, "suites": suites, "reps": args.reps, "threads": args.threads, "quick": args.quick, "only": args.only, "levels": args.levels, "tools": tools.describe()}
    name = args.name or time.strftime("%Y%m%d-%H%M%S")
    text = report(meta, bench.records, compare)
    (OUT / f"{name}.json").write_text(json.dumps({"meta": meta, "records": bench.records}, indent=1))
    (OUT / f"{name}.md").write_text(text)
    print(text)
    print(f"written: {OUT / name}.json, .md", file=sys.stderr)


if __name__ == "__main__":
    main()
