// 检查每个 .rs 文件里 `#[mlir::op]`、`#[mlir::ty]`、`#[mlir::attr]` 合起来最多出现一个（SPEC 6.6）。
// 用法：node scripts/quality/one_macro_per_file.js [file.rs...]
//   不给文件时扫描仓库里的全部 .rs（含还没 add 的）；有违规时逐处列出并以 1 退出。
// 测试文件同样算；注释和字符串里的不算。
const fs = require("fs");
const path = require("path");
const { execFileSync } = require("child_process");

const root = path.resolve(__dirname, "../..");
const given = process.argv.slice(2);
const files = given.length
  ? given
  : execFileSync("git", ["ls-files", "-z", "-co", "--exclude-standard", "--", "*.rs"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 })
      .split("\0")
      .filter(Boolean)
      .map((f) => path.join(root, f))
      .filter((f) => fs.existsSync(f)); // 工作区里已删、还没提交的

const MACRO = /#\s*\[\s*(?:::)?(?:\w+::)*mlir::(op|ty|attr)\b/g;

// 注释、字符串、字符字面量换成空格，换行留着，行号不变
function blank(src) {
  const LEX = /\/\/[^\n]*|\/\*|\b(?:b|c)?r(#*)"[\s\S]*?"\1|"(?:\\[\s\S]|[^"\\])*"|'(?:\\(?:u\{[^}]*\}|x..|.)|[^\\'\n])'/g;
  const wipe = (s) => s.replace(/[^\n]/g, " ");
  let out = "";
  let at = 0;
  for (let m; (m = LEX.exec(src)); ) {
    let end = LEX.lastIndex;
    if (m[0] === "/*") {
      // 块注释可以嵌套
      const edge = /\/\*|\*\//g;
      edge.lastIndex = end;
      let depth = 1;
      for (let e; depth && (e = edge.exec(src)); ) depth += e[0] === "/*" ? 1 : -1;
      end = depth ? src.length : edge.lastIndex;
    }
    out += src.slice(at, m.index) + wipe(src.slice(m.index, end));
    at = LEX.lastIndex = end;
  }
  return out + src.slice(at);
}

let bad = 0;
for (const f of files) {
  const src = fs.readFileSync(f, "utf8");
  if ((src.match(MACRO) || []).length < 2) continue;
  const code = blank(src);
  const hits = [...code.matchAll(MACRO)];
  if (hits.length < 2) continue;
  bad++;
  console.log(`${path.relative(root, path.resolve(f))}：${hits.length} 个`);
  for (const h of hits) console.log(`  :${code.slice(0, h.index).split("\n").length} #[mlir::${h[1]}]`);
}
if (bad) console.log(`${bad} 个文件里不止一个 #[mlir::op] / #[mlir::ty] / #[mlir::attr]，应拆成一个文件一个`);
process.exit(bad ? 1 : 0);
