import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/optim-small.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

// Replays tests/data/calibration_curves.tsv (read in place) with the bounds of the Rust test.
const path = process.env.RICEMATH_OPTIM_SMALL_WASM;
assert.ok(path, "RICEMATH_OPTIM_SMALL_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

interface Row {
  kind: string;
  curve: string;
  p: number[];
  xs: number[];
  ys: number[];
  w: number[];
  cov: number[];
  extra: number[];
  e: number[];
}
const names: Record<string, string> = {
  logistic4: "logistic4",
  logistic5: "logistic5",
  michaelis_menten: "michaelisMenten",
};
const list = (text: string): number[] => (text === "" ? [] : text.split(",").map(Number));
const col = (values: number[]): number[][] => values.map((v: number): number[] => [v]);
const text = await readFile(
  new URL("../../tests/data/calibration_curves.tsv", import.meta.url),
  "utf8",
);
const rows: Row[] = text
  .split("\n")
  .filter((l: string): boolean => l !== "" && !l.startsWith("#") && !l.startsWith("kind\t"))
  .map((line: string): Row => {
    const c = line.split("\t");
    return {
      kind: c[0] ?? "",
      curve: names[c[1] ?? ""] ?? "",
      p: list(c[2] ?? ""),
      xs: list(c[3] ?? ""),
      ys: list(c[4] ?? ""),
      w: list(c[5] ?? ""),
      cov: list(c[6] ?? ""),
      extra: list(c[7] ?? ""),
      e: list(c[8] ?? ""),
    };
  });
const of = (kind: string): Row[] => {
  const found = rows.filter((r: Row): boolean => r.kind === kind);
  assert.ok(found.length > 0, `no rows of kind ${kind}`);
  return found;
};
function close(got: number, want: number, rel: number, floor: number, what: string): void {
  assert.ok(
    Math.abs(got - want) <= rel * Math.abs(want) + floor,
    `${what}: ${String(got)} vs ${String(want)}`,
  );
}
const peak = (values: number[]): number =>
  values.reduce((a: number, v: number): number => Math.max(a, Math.abs(v)), 0);

await test("Given the reference rows, when value and gradient run, then they match the Rust bounds", (): void => {
  for (const r of of("value")) {
    const x = r.xs[0] ?? 0;
    close(functions.curve_value(r.curve, col(r.p), x), r.e[0] ?? 0, 1e-13, 1e-14, "value");
    const g = functions.curve_gradient(r.curve, col(r.p), x).flat();
    const scale = peak(r.e.slice(1));
    g.slice(1).forEach((v: number, i: number): void => {
      close(v, r.e[1 + i] ?? 0, 1e-11, 1e-13 * scale, "gradient");
    });
  }
  for (const r of of("value_u")) {
    const v = functions.curve_value_u(r.curve, col(r.p), col(r.cov), r.xs[0] ?? 0).flat();
    close(v[0] ?? 0, r.e[0] ?? 0, 1e-13, 1e-14, "value");
    close(v[1] ?? 0, r.e[1] ?? 0, 1e-9, 1e-14, "sd");
  }
});

await test("Given the reference rows, when inverse and half response run, then they match the Rust bounds", (): void => {
  for (const r of of("inverse")) {
    close(
      functions.curve_inverse(r.curve, col(r.p), r.ys[0] ?? 0),
      r.e[0] ?? 0,
      1e-9,
      0,
      "inverse",
    );
  }
  for (const r of of("inverse_u")) {
    const v = functions
      .curve_inverse_u(r.curve, col(r.p), col(r.cov), r.ys[0] ?? 0, r.extra[0] ?? 0)
      .flat();
    close(v[0] ?? 0, r.e[0] ?? 0, 1e-9, 0, "x");
    close(v[1] ?? 0, r.e[1] ?? 0, 1e-7, 0, "sd");
  }
  for (const r of of("half")) {
    close(functions.curve_half_response(r.curve, col(r.p)), r.e[0] ?? 0, 1e-10, 0, "half");
  }
  for (const r of of("half_u")) {
    const v = functions.curve_half_response_u(r.curve, col(r.p), col(r.cov)).flat();
    close(v[0] ?? 0, r.e[0] ?? 0, 1e-10, 0, "half");
    close(v[1] ?? 0, r.e[1] ?? 0, 1e-7, 0, "half sd");
  }
});

await test("Given the reference rows, when a fit runs, then parameters, cost and covariance match", (): void => {
  for (const [kind, tol] of [
    ["fit_exact", 1e-6],
    ["fit_noise", 1e-5],
  ] as const) {
    for (const r of of(kind)) {
      const n = r.p.length;
      const start = functions.curve_start(r.curve, col(r.xs), col(r.ys));
      assert.equal(start.length, n);
      assert.ok(Number(functions.curve_work_len(r.curve, r.xs.length)) > 0);
      const fit = functions.curve_fit(r.curve, col(r.xs), col(r.ys), col(r.w)).flat();
      const p = fit.slice(5);
      p.forEach((v: number, i: number): void => {
        close(v, r.e[i] ?? 0, tol, tol, "parameter");
      });
      close(fit[0] ?? 0, r.e[n] ?? 0, 1e-6, 1e-12, "cost");
      const cov = functions
        .curve_covariance(r.curve, col(r.xs), col(r.w), fit[0] ?? 0, col(p))
        .flat();
      const scale = peak(r.e.slice(n + 1));
      cov.forEach((v: number, i: number): void => {
        close(v, r.e[n + 1 + i] ?? 0, 1e-3, 1e-3 * scale + 1e-14, "covariance");
      });
    }
  }
});

await test("Given invalid input, when a curve function runs, then Excel gets #NUM! naming the input", (): void => {
  const p = col([0.1, 1.3, 0.7, 4.0]);
  assert.throws((): unknown => functions.curve_inverse("logistic4", p, 5.0), /#NUM!.*y/);
  assert.throws(
    (): unknown => functions.curve_value("logistic5", col([0, 1, 0, 1, -1]), 1),
    /#NUM!/,
  );
  assert.throws((): unknown => functions.curve_value("cubic", p, 1), /#VALUE!|#NUM!/);
  for (const r of of("no_curve")) {
    assert.throws((): unknown => functions.curve_start(r.curve, col(r.xs), col(r.ys)), /#NUM!.*y/);
  }
});
