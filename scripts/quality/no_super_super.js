// 把 Rust 源码里的 `super::super(::super)*` 换成从 `crate::` 起的绝对路径。
// 用法（在仓库根目录）：node scripts/quality/no_super_super.js [--write] [file.rs...]
//   不给文件时扫描 git 管理的全部 .rs；不带 --write 只检查，有 `super::super` 时列出并以 1 退出。
// 模块路径 = 文件在 src/ 下的位置（mod.rs / lib.rs / main.rs 取目录）+ 所在的内联 `mod x { }`。
// 字符串、字符字面量里不换；注释（含文档链接）里照换。`pub(in crate)` 收成 `pub(crate)`。
const fs = require("fs");
const { execSync } = require("child_process");

const write = process.argv[2] === "--write";
const given = process.argv.slice(write ? 3 : 2);
const files = given.length
  ? given
  : execSync("git grep -l --no-color 'super::super' -- '*.rs' || true", { encoding: "utf8", maxBuffer: 1 << 28 }).split("\n").filter(Boolean);

function fileModule(p) {
  const i = p.indexOf("/src/");
  if (i < 0) throw new Error(`${p}: not under src/`);
  const segs = p.slice(i + 5).replace(/\.rs$/, "").split("/");
  const last = segs[segs.length - 1];
  if (last === "mod" || last === "lib" || last === "main") segs.pop();
  return segs;
}

const isId = (c) => c !== undefined && /[A-Za-z0-9_]/.test(c);

function rewrite(p, src) {
  const base = fileModule(p);
  const mods = []; // { name, depth }
  let depth = 0;
  let out = "";
  let n = 0;
  let i = 0;
  const len = src.length;
  // 在 code / comment 里遇到 super 链时替换
  const trySuper = () => {
    if (!src.startsWith("super", i) || isId(src[i - 1]) || src.slice(Math.max(0, i - 2), i) === "::") return false;
    const m = /^super(?:::super)+\b/.exec(src.slice(i, i + 200));
    if (!m) return false;
    const k = m[0].split("::").length;
    const path = base.concat(mods.map((x) => x.name));
    if (k > path.length) throw new Error(`${p}: ${k} supers at depth ${path.length} (offset ${i})`);
    out += ["crate", ...path.slice(0, path.length - k)].join("::");
    i += m[0].length;
    n++;
    return true;
  };
  while (i < len) {
    const c = src[i];
    const d = src[i + 1];
    // 行注释
    if (c === "/" && d === "/") {
      const e = src.indexOf("\n", i);
      const end = e < 0 ? len : e;
      while (i < end) {
        if (!trySuper()) out += src[i++];
      }
      continue;
    }
    // 块注释（可嵌套）
    if (c === "/" && d === "*") {
      let lvl = 0;
      do {
        if (src.startsWith("/*", i)) { lvl++; out += "/*"; i += 2; continue; }
        if (src.startsWith("*/", i)) { lvl--; out += "*/"; i += 2; continue; }
        if (!trySuper()) out += src[i++];
      } while (lvl > 0 && i < len);
      continue;
    }
    // 原始字符串 r"…" / r#"…"# / br"…"
    const raw = /^b?r(#*)"/.exec(src.slice(i, i + 20));
    if (raw && !isId(src[i - 1])) {
      const close = '"' + raw[1];
      const e = src.indexOf(close, i + raw[0].length);
      const end = e + close.length;
      out += src.slice(i, end);
      i = end;
      continue;
    }
    // 普通字符串
    if (c === '"') {
      let j = i + 1;
      while (j < len && src[j] !== '"') j += src[j] === "\\" ? 2 : 1;
      out += src.slice(i, j + 1);
      i = j + 1;
      continue;
    }
    // 字符字面量（与生命周期区分：'x' / '\n' / '\u{..}'）
    if (c === "'") {
      const ch = /^'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^\\'])'/u.exec(src.slice(i, i + 12));
      if (ch) { out += ch[0]; i += ch[0].length; continue; }
    }
    // 内联 mod
    if (c === "m" && !isId(src[i - 1])) {
      const mm = /^mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{/.exec(src.slice(i, i + 100));
      if (mm) {
        mods.push({ name: mm[1], depth });
        depth++;
        out += mm[0];
        i += mm[0].length;
        continue;
      }
    }
    if (c === "{") depth++;
    if (c === "}") {
      depth--;
      if (mods.length && mods[mods.length - 1].depth === depth) mods.pop();
    }
    if (trySuper()) continue;
    out += c;
    i++;
  }
  if (depth !== 0 || mods.length) throw new Error(`${p}: unbalanced braces (depth ${depth})`);
  out = out.replace(/pub\(in crate\)/g, "pub(crate)");
  return { out, n };
}

let total = 0;
let changed = 0;
for (const p of files) {
  const src = fs.readFileSync(p, "utf8");
  const { out, n } = rewrite(p, src);
  if (n && out !== src) {
    total += n;
    changed++;
    if (write) fs.writeFileSync(p, out);
    else console.log(`${p}: ${n}`);
  }
}
console.log(`${write ? "rewrote" : "found"} ${total} super::super in ${changed} files`);
if (!write && total) process.exit(1);
