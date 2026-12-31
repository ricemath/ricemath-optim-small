import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = dirname(excel);
const read = (path) => readFileSync(join(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  const matrix = type.trim() === "number[][]";
  if (!matrix && !["number", "number | string"].includes(type.trim()))
    fail("Unsupported type: " + type);
  return {
    type: type.includes("|") ? "any" : "number",
    dimensionality: matrix ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read("src/" + file);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\{]+)\{/g,
    )) {
      const [, block, name, args, result] = match;
      if (!block.includes("@customfunction")) continue;
      const lines = block.split("\n").map((line) => line.replace(/^\s*\* ?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id || functions.some((fn) => fn.id === id)) fail(name + ": missing or duplicate id");
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(name + ": missing description");
      const parameters = args
        .split(",")
        .filter((arg) => arg.trim())
        .map((arg) => {
          const [param, type] = arg.trim().split(/\s*:\s*/);
          const description = lines
            .find((line) => line.startsWith("@param " + param + " "))
            ?.slice(param.length + 8)
            .trim();
          if (!description) fail(name + ": missing @param " + param + " text");
          return { name: param, description, ...shape(type) };
        });
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = join(excel, "generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, expected);
    return;
  }
  const actual = readFileSync(path, "utf8").split("\n");
  let id = data.functions[0].id;
  for (const [i, line] of expected.split("\n").entries()) {
    const match = /"id": "([^"]+)"/.exec(line);
    if (match) id = match[1];
    if (actual[i] !== line) fail(id + ": functions.json differs at line " + (i + 1));
  }
  if (actual.length !== expected.split("\n").length)
    fail(id + ": functions.json differs at line " + actual.length);
}
// A strict XML subset suffices for this manifest: no DTDs, entities or external input.
function xml(source) {
  const stack = [];
  const nodes = [];
  let end = 0;
  for (const token of source.matchAll(/<\?xml[^?]*\?>|<!--[\s\S]*?-->|<\/?[A-Za-z][^<>]*>/g)) {
    const text = source.slice(end, token.index);
    if (/[<&]/.test(text) || (!stack.length && text.trim())) fail("Malformed XML text");
    if (stack.length) stack.at(-1).text += text.trim();
    end = token.index + token[0].length;
    if (token[0].startsWith("<?") || token[0].startsWith("<!--")) continue;
    const tag = /^<(\/?)([\w:.-]+)([\s\S]*?)(\/?)>$/.exec(token[0]);
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop()?.name !== tag[2]) fail("Malformed XML close tag");
    } else {
      const attrs = {};
      const rest = tag[3].replace(/\s+([\w:.-]+)="([^"<&]*)"/g, (_, key, value) => {
        if (Object.hasOwn(attrs, key)) fail("Duplicate XML attribute");
        attrs[key] = value;
        return "";
      });
      if (rest.trim() || (!stack.length && nodes.length)) fail("Malformed XML element");
      const node = { name: tag[2], attrs, text: "" };
      nodes.push(node);
      if (!tag[4]) stack.push(node);
    }
  }
  if (stack.length || source.slice(end).trim() || nodes[0]?.name !== "OfficeApp")
    fail("Malformed XML document");
  return nodes;
}
const resources = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function checkManifest() {
  const nodes = xml(read("manifest.xml"));
  const value = (name) => nodes.find((node) => node.name === name)?.text;
  if (!/^[\da-f]{8}(-[\da-f]{4}){3}-[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("Manifest Id must be a GUID");
  if (value("Version") !== JSON.parse(read("package.json")).version + ".0")
    fail("Manifest Version mismatch");
  const strings = new Map(
    nodes.filter((n) => n.name === "bt:String").map((n) => [n.attrs.id, n.attrs.DefaultValue]),
  );
  const namespace = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (strings.get(namespace) !== "OPTIMSMALL") fail("Manifest namespace must be OPTIMSMALL");
  const urls = nodes.filter((n) => n.name === "bt:Url");
  const ids = new Set(urls.map((n) => n.attrs.id));
  for (const node of nodes.filter((n) => n.attrs.resid && n.name !== "Namespace")) {
    if (!ids.has(node.attrs.resid)) fail("Missing resource: " + node.attrs.resid);
  }
  for (const url of [
    ...urls.map((n) => n.attrs.DefaultValue),
    ...nodes
      .filter((n) => n.name === "SourceLocation" && n.attrs.DefaultValue)
      .map((n) => n.attrs.DefaultValue),
  ]) {
    if (!url?.startsWith("https://localhost:3000/")) fail("Invalid resource URL: " + url);
    const path = url.slice("https://localhost:3000/".length);
    if (!Object.hasOwn(resources, path) || !existsSync(join(excel, resources[path])))
      fail("Missing resource: " + path);
  }
}
function build(out) {
  if (!out) fail("Usage: build <out>");
  functionsJson(true);
  checkManifest();
  const dist = resolve(out);
  mkdirSync(dist, { recursive: true });
  execFileSync("tsc", ["-p", join(excel, "tsconfig.json"), "--rootDir", root, "--outDir", dist], {
    stdio: "inherit",
  });
  const copy = (from, to) => {
    const dest = join(dist, to);
    mkdirSync(dirname(dest), { recursive: true });
    cpSync(from, dest);
  };
  copy(join(excel, "package.json"), "package.json");
  for (const path of ["src/functions.html", "generated/functions.json", "manifest.xml"])
    copy(join(excel, path), "excel/" + path);
  copy(join(root, "wasm/js/optim-small.js"), "wasm/js/optim-small.js");
  const wasm = join(root, "target/wasm/ricemath_optim_small_wasm.wasm");
  const release = join(
    root,
    "target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm",
  );
  if (existsSync(wasm) || existsSync(release))
    copy(existsSync(wasm) ? wasm : release, "excel/src/ricemath_optim_small_wasm.wasm");
  else throw new Error("MISSING TOOL: WebAssembly module is not built");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
