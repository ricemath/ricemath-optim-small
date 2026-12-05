import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex: string): number => {
    assert.match(hex, /^[a-f0-9]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_OPTIM_SMALL_RESULTS;
  assert.ok(path, "RICEMATH_OPTIM_SMALL_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trim().split(/\r?\n/);
  const rows = lines.filter((line: string): boolean => line.startsWith("R\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`);
  assert.ok(rows.length > 0, "native results must contain R lines");
  return rows
    .map((line: string): string[] => line.split("\t"))
    .filter((row: string[]): boolean => row[1] === "f64");
}

export async function fixtures(): Promise<Record<string, string>[]> {
  const rows: Record<string, string>[] = [];
  for (const folder of ["fixtures", "data"]) {
    const root = new URL(`../../../tests/${folder}/`, import.meta.url);
    for (const file of (await readdir(root)).filter((name: string): boolean =>
      name.endsWith(".tsv"),
    )) {
      const lines = (await readFile(new URL(file, root), "utf8"))
        .split(/\r?\n/)
        .filter((line: string): boolean => line.length > 0 && !line.startsWith("#"));
      const header = lines.shift()?.split("\t");
      assert.ok(header);
      for (const line of lines) {
        const fields = line.split("\t");
        assert.equal(fields.length, header.length, file);
        rows.push(
          Object.fromEntries(
            header.map((key: string, i: number): [string, string] => [key, fields[i] ?? "-"]),
          ),
        );
      }
    }
  }
  return rows;
}
