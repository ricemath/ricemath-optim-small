import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";
import { readdirSync } from "node:fs";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = import.meta.dirname;
const config = ts.readConfigFile(join(root, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
const tests = readdirSync(join(root, "tests"), { recursive: true })
  .filter((file) => typeof file === "string" && file.endsWith(".ts"))
  .map((file) => join(root, "tests", file));
const program = ts.createProgram([...parsed.fileNames, ...tests], {
  ...parsed.options,
  types: ["node"],
  typeRoots: [join(tools, "node_modules/@types")],
});
export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
