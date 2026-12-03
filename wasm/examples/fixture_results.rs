//! Native results of every fixture row through the numbered calls: one `R` line per row, then `END <count>`.
//! Columns: type, function, problem, arguments, results (16 hex digits of `to_bits`), status, detail field.
use core::cell::Cell;
use ricemath_optim_small::{Float, Options};
use ricemath_optim_small_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write;

const PROBLEMS: [&str; 19] = [
    "parabola",
    "cosine",
    "exp_lin",
    "recip",
    "offset",
    "far",
    "edge",
    "nan_fn",
    "sphere3",
    "rosenbrock",
    "beale",
    "booth",
    "ellipse4",
    "far2",
    "offset2",
    "rosen_ls",
    "exp_fit",
    "quad_fit",
    "circle",
];
const EXP_Y: [f64; 8] = [2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06];
const QUAD_Y: [f64; 6] = [1.1, 1.9, 3.2, 4.8, 7.1, 9.9];
const CIRCLE: [(f64, f64); 6] = [
    (4.0, 2.1),
    (3.1, 4.2),
    (1.0, 5.0),
    (-1.9, 2.9),
    (-2.1, 0.8),
    (1.2, -1.0),
];
const ELL: [(f64, f64); 4] = [(1.0, 1.0), (10.0, -1.0), (100.0, 2.0), (1000.0, 0.5)];

fn g<T: Float>(x: &[T], i: usize) -> T {
    x.get(i).copied().unwrap_or(T::NAN)
}
fn rows_of(p: &str) -> usize {
    match p {
        "rosen_ls" => 2,
        "exp_fit" => 8,
        "quad_fit" | "circle" => 6,
        _ => 0,
    }
}
fn scalar<T: Float>(p: &str, x: T) -> T {
    let c = T::from_f64;
    match p {
        "parabola" => (x - c(2.0)) * (x - c(2.0)),
        "cosine" => x.cos(),
        "exp_lin" => x.exp() - c(2.0) * x,
        "recip" => x + c(1.0) / x,
        "offset" => c(1000.0) + (x - c(0.3)) * (x - c(0.3)),
        "far" => (x - c(1000.25)) * (x - c(1000.25)),
        "edge" => x,
        _ => T::NAN,
    }
}
fn nvar<T: Float>(p: &str, x: &[T]) -> T {
    let c = T::from_f64;
    let (x0, x1, x2) = (g(x, 0), g(x, 1), g(x, 2));
    match p {
        "sphere3" => {
            (x0 - c(1.0)) * (x0 - c(1.0))
                + (x1 + c(2.0)) * (x1 + c(2.0))
                + (x2 - c(0.5)) * (x2 - c(0.5))
        }
        "rosenbrock" => {
            let (a, b) = (x1 - x0 * x0, c(1.0) - x0);
            c(100.0) * (a * a) + b * b
        }
        "beale" => {
            let a = c(1.5) - x0 + x0 * x1;
            let b = c(2.25) - x0 + x0 * (x1 * x1);
            let d = c(2.625) - x0 + x0 * (x1 * x1 * x1);
            a * a + b * b + d * d
        }
        "booth" => {
            let (a, b) = (x0 + c(2.0) * x1 - c(7.0), c(2.0) * x0 + x1 - c(5.0));
            a * a + b * b
        }
        "ellipse4" => x.iter().zip(ELL).fold(c(0.0), |s, (xi, (w, ci))| {
            s + c(w) * ((*xi - c(ci)) * (*xi - c(ci)))
        }),
        "far2" => (x0 - c(100.5)) * (x0 - c(100.5)) + c(2.0) * ((x1 + c(50.25)) * (x1 + c(50.25))),
        "offset2" => c(100.0) + ((x0 - c(0.5)) * (x0 - c(0.5)) + (x1 - c(0.25)) * (x1 - c(0.25))),
        _ => T::NAN,
    }
}
fn resid<T: Float>(p: &str, x: &[T], r: &mut [T]) {
    let c = T::from_f64;
    let (x0, x1, x2) = (g(x, 0), g(x, 1), g(x, 2));
    for (k, rk) in r.iter_mut().enumerate() {
        let t = T::from_len(k);
        *rk = match (p, k) {
            ("rosen_ls", 0) => c(10.0) * (x1 - x0 * x0),
            ("rosen_ls", _) => c(1.0) - x0,
            ("exp_fit", _) => x0 * (x1 * t).exp() - c(EXP_Y.get(k).copied().unwrap_or(0.0)),
            ("quad_fit", _) => x0 + t * (x1 + t * x2) - c(QUAD_Y.get(k).copied().unwrap_or(0.0)),
            ("circle", _) => {
                let (px, py) = CIRCLE.get(k).copied().unwrap_or((0.0, 0.0));
                let (dx, dy) = (c(px) - x0, c(py) - x1);
                (dx * dx + dy * dy).sqrt() - x2
            }
            _ => T::NAN,
        };
    }
}
fn jac<T: Float>(p: &str, x: &[T], j: &mut [T]) {
    let c = T::from_f64;
    let (x0, x1) = (g(x, 0), g(x, 1));
    let n = x.len().max(1);
    for (k, row) in j.chunks_exact_mut(n).enumerate() {
        let t = T::from_len(k);
        let e = (x1 * t).exp();
        let (px, py) = CIRCLE.get(k).copied().unwrap_or((0.0, 0.0));
        let (dx, dy) = (c(px) - x0, c(py) - x1);
        let d = (dx * dx + dy * dy).sqrt();
        let vals: [T; 3] = match p {
            "rosen_ls" if k == 0 => [-c(20.0) * x0, c(10.0), T::NAN],
            "rosen_ls" => [-c(1.0), c(0.0), T::NAN],
            "exp_fit" => [e, x0 * t * e, T::NAN],
            "quad_fit" => [c(1.0), t, t * t],
            "circle" => [-dx / d, -dy / d, -c(1.0)],
            _ => [T::NAN; 3],
        };
        row.iter_mut().zip(vals).for_each(|(a, b)| *a = b);
    }
}
std::thread_local! { static CTX: Cell<(bool, usize, &'static str)> = const { Cell::new((false, 0, "")) }; }
fn idx(v: f64) -> usize {
    v.to_string().parse().unwrap_or(0)
}
fn host<T: Float>(slot: u32, x: f64, kind: usize, p: &str) -> f64 {
    if kind == 0 {
        return scalar::<T>(p, T::from_f64(x)).to_f64();
    }
    let ptr = usize::try_from(x.to_bits()).unwrap_or(0) as *mut f64;
    // SAFETY: the module passes the address of a live frame of at least two numbers.
    let head = unsafe { core::slice::from_raw_parts(ptr, 2) };
    let (n, k) = (idx(g(head, 0)), idx(g(head, 1)));
    // SAFETY: the frame holds `2 + n + k` numbers and no other reference to it exists during the call.
    let frame = unsafe { core::slice::from_raw_parts_mut(ptr, 2 + n + k) };
    let (inp, out) = frame.split_at_mut(2 + n);
    let v: Vec<T> = inp.iter().skip(2).map(|v| T::from_f64(*v)).collect();
    if kind == 1 {
        return nvar(p, &v).to_f64();
    }
    let mut r = vec![T::ZERO; k];
    if slot == 0 {
        resid(p, &v, &mut r);
    } else {
        jac(p, &v, &mut r);
    }
    out.iter_mut().zip(r).for_each(|(a, b)| *a = b.to_f64());
    0.0
}
/// Host function of the module imports: the problem of the row answers by slot.
#[unsafe(no_mangle)]
extern "C" fn rm_optimsmall_host_call(slot: u32, x: f64) -> f64 {
    let (single, kind, p) = CTX.with(Cell::get);
    if single {
        host::<f32>(slot, x, kind, p)
    } else {
        host::<f64>(slot, x, kind, p)
    }
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}
fn list(s: &str) -> Vec<f64> {
    if s == "-" || s.is_empty() {
        Vec::new()
    } else {
        s.split(',').map(num).collect()
    }
}
fn defaults<T: Float>() -> [f64; 7] {
    let o = Options::<T>::default();
    [
        o.xtol_abs.to_f64(),
        o.xtol_rel.to_f64(),
        o.ftol_abs.to_f64(),
        o.ftol_rel.to_f64(),
        o.gtol.to_f64(),
        f64::from(o.max_iter),
        f64::from(o.max_evals),
    ]
}
struct Call {
    func: u32,
    args: Vec<f64>,
    problem: &'static str,
    error: Option<String>,
}
fn lens(v: &[f64]) -> Vec<f64> {
    [
        vec![f64::from(u32::try_from(v.len()).unwrap_or(0))],
        v.to_vec(),
    ]
    .concat()
}
fn build(file: &str, head: &[&str], row: &[&str], single: bool) -> Option<Call> {
    let get = |n: &str| {
        head.iter()
            .position(|h| *h == n)
            .and_then(|i| row.get(i).copied())
            .unwrap_or("-")
    };
    if get("variant").starts_with("short_") {
        return None; // the module allocates its own work and output lists
    }
    let mut name = get("function");
    if name == "evaluations" || name == "error" {
        name = if file.contains("hessian") {
            "hessian_fd"
        } else {
            "gradient_richardson"
        };
    }
    let problem = PROBLEMS
        .iter()
        .copied()
        .find(|p| *p == get("problem"))
        .unwrap_or(if get("function") == "error" {
            "sphere3"
        } else {
            ""
        });
    let o = row_options(&get, name, single);
    let x0 = list(
        if get("x") != "-" && file.contains("rich") || file.contains("hessian") {
            get("x")
        } else {
            get("x0")
        },
    );
    let mut error =
        (get("error") != "-" && !get("error").is_empty()).then(|| get("error").to_string());
    if get("function") == "error" {
        error = Some("InvalidInput".into());
    }
    let mut x0 = x0;
    if get("variant") == "empty_x" || problem.is_empty() && get("problem") == "empty_x" {
        x0.clear();
    }
    if get("problem") == "nan_x" {
        x0 = vec![f64::NAN];
    }
    let start: Vec<f64> = match problem {
        "exp_fit" => vec![1.0, -0.1],
        "quad_fit" => vec![1.0, 0.5, 0.25],
        _ if file.contains("lm_robust") => vec![0.0, 0.0, 1.0],
        _ => x0.clone(),
    };
    let args = arguments(&get, &mut name, problem, single, o, x0, start)?;
    let func = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())?;
    Some(Call {
        func: u32::try_from(func).ok()?,
        args,
        problem,
        error,
    })
}
fn row_options<'a>(get: &impl Fn(&str) -> &'a str, name: &str, single: bool) -> [f64; 7] {
    let mut o = if single {
        defaults::<f32>()
    } else {
        defaults::<f64>()
    };
    let set = |o: &mut [f64; 7], from: &str, to: &[usize]| {
        if from != "-" {
            for i in to {
                if let Some(value) = o.get_mut(*i) {
                    *value = num(from);
                }
            }
        }
    };
    set(&mut o, get("xtol"), &[0, 1]);
    set(&mut o, get("ftol"), &[2, 3]);
    set(&mut o, get("max_evals"), &[6]);
    if name.starts_with("levenberg_marquardt_r") {
        o = [
            if single { 1e-4 } else { 1e-9 },
            if single { 1e-4 } else { 1e-9 },
            o[2],
            if single { 1e-4 } else { 1e-9 },
            o[4],
            o[5],
            o[6],
        ];
    }
    o
}
fn arguments<'a>(
    get: &impl Fn(&str) -> &'a str,
    name: &mut &str,
    problem: &str,
    single: bool,
    o: [f64; 7],
    x0: Vec<f64>,
    start: Vec<f64>,
) -> Option<Vec<f64>> {
    let m = get("extra")
        .parse::<usize>()
        .unwrap_or_else(|_| rows_of(problem));
    let cat = |v: Vec<Vec<f64>>| v.concat();
    let args = match *name {
        "golden" | "brent_min" | "bracket_min" => {
            cat(vec![vec![0.0, num(get("a")), num(get("b"))], o.to_vec()])
        }
        "nelder_mead" | "powell" => cat(vec![vec![0.0], o.to_vec(), x0]),
        "gradient_fd" | "gradient_richardson" | "hessian_fd" => cat(vec![vec![0.0], x0]),
        "jacobian_fd" => {
            let mut r0 = vec![0.0; m];
            if single {
                let mut r = vec![0.0_f32; m];
                let x = x0.iter().map(|v| f32::from_f64(*v)).collect::<Vec<_>>();
                resid::<f32>(problem, &x, &mut r);
                r0 = r.into_iter().map(f64::from).collect();
            } else {
                resid::<f64>(problem, &x0, &mut r0);
            }
            if get("variant") == "empty_r0" {
                r0.clear();
            }
            cat(vec![vec![0.0], lens(&x0), r0])
        }
        "levenberg_marquardt" => cat(vec![
            vec![0.0, 1.0, f64::from(u32::try_from(m).unwrap_or(0))],
            o.to_vec(),
            x0,
        ]),
        "levenberg_marquardt_fd" => cat(vec![
            vec![0.0, f64::from(u32::try_from(m).unwrap_or(0))],
            o.to_vec(),
            x0,
        ]),
        "levenberg_marquardt_robust" => {
            let loss = ["linear", "soft_l1", "huber", "cauchy", "arctan"]
                .iter()
                .position(|l| *l == get("loss"))?;
            cat(vec![
                vec![
                    0.0,
                    1.0,
                    f64::from(u32::try_from(m).unwrap_or(0)),
                    f64::from(u32::try_from(loss).unwrap_or(0)),
                    num(get("f_scale")),
                ],
                o.to_vec(),
                start,
            ])
        }
        "levenberg_marquardt_weighted" if m > 0 => cat(vec![
            vec![0.0, 1.0, f64::from(u32::try_from(m).unwrap_or(0))],
            lens(&list(get("weights"))),
            o.to_vec(),
            x0,
        ]),
        "nelder_mead_bounded" | "powell_bounded" => cat(vec![
            vec![0.0],
            o.to_vec(),
            lens(&x0),
            lens(&list(get("lower"))),
            list(get("upper")),
        ]),
        _ => return matrix_arguments(get, name, single),
    };
    Some(args)
}
fn matrix_arguments<'a>(
    get: &impl Fn(&str) -> &'a str,
    name: &mut &str,
    single: bool,
) -> Option<Vec<f64>> {
    let parts: Vec<&str> = if get("extra") == "-" {
        get("input")
    } else {
        get("extra")
    }
    .split(';')
    .collect();
    let p = |i: usize| parts.get(i).copied().unwrap_or("-");
    let cat = |v: Vec<Vec<f64>>| v.concat();
    Some(match *name {
        "covariance" => cat(vec![vec![num(p(0)), num(p(1)), num(p(3))], list(p(2))]),
        "cholesky_solve" => {
            let mut l = Vec::new();
            let a = cat(vec![vec![num(p(0))], list(p(1))]);
            let r = if single {
                call::<f32>(3, &a, &mut l)
            } else {
                call::<f64>(3, &a, &mut l)
            };
            if r.is_err() {
                *name = "cholesky_factor";
                a
            } else {
                cat(vec![vec![num(p(0))], lens(&l), list(p(2))])
            }
        }
        "cholesky_logdet" | "cholesky_inverse" | "standard_errors" | "correlation" => {
            cat(vec![vec![num(p(0))], list(p(1))])
        }
        "cholesky_rank1_update" => cat(vec![vec![num(p(0))], lens(&list(p(1))), list(p(2))]),
        "covariance_unscaled" => cat(vec![vec![num(p(0)), num(p(1))], list(p(2))]),
        _ => return None,
    })
}
fn kind(func: u32) -> usize {
    match func {
        0..=2 | 16 => 0,
        6 | 8 | 9 | 15 | 17 | 27 | 28 => 1,
        _ => 2,
    }
}
fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        "-".into()
    } else {
        v.iter()
            .map(|x| format!("{:016x}", x.to_bits()))
            .collect::<Vec<_>>()
            .join(",")
    }
}
const FILES: [(&str, &str, &str); 9] = [
    (
        "cases",
        include_str!("../../tests/fixtures/cases.tsv"),
        include_str!("../../tests/fixtures/cases_f32.tsv"),
    ),
    (
        "cholesky_extras",
        include_str!("../../tests/data/cholesky_extras.tsv"),
        include_str!("../../tests/data/cholesky_extras_f32.tsv"),
    ),
    (
        "covariance_extras",
        include_str!("../../tests/data/covariance_extras.tsv"),
        include_str!("../../tests/data/covariance_extras_f32.tsv"),
    ),
    (
        "rich",
        include_str!("../../tests/data/gradient_richardson.tsv"),
        include_str!("../../tests/data/gradient_richardson_f32.tsv"),
    ),
    (
        "hessian",
        include_str!("../../tests/data/hessian_fd.tsv"),
        include_str!("../../tests/data/hessian_fd_f32.tsv"),
    ),
    (
        "lm_robust",
        include_str!("../../tests/data/lm_robust.tsv"),
        include_str!("../../tests/data/lm_robust_f32.tsv"),
    ),
    (
        "lm_weighted",
        include_str!("../../tests/data/lm_weighted.tsv"),
        include_str!("../../tests/data/lm_weighted_f32.tsv"),
    ),
    (
        "nm_bounded",
        include_str!("../../tests/data/nm_bounded.tsv"),
        include_str!("../../tests/data/nm_bounded_f32.tsv"),
    ),
    (
        "powell_bounded",
        include_str!("../../tests/data/powell_bounded.tsv"),
        include_str!("../../tests/data/powell_bounded_f32.tsv"),
    ),
];
fn run() -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    let mut count = 0_usize;
    let mut buf = Vec::new();
    for (file, text64, text32) in FILES {
        for (single, text) in [(false, text64), (true, text32)] {
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let head: Vec<&str> = lines.next().ok_or("no header")?.split('\t').collect();
            for line in lines {
                let row: Vec<&str> = line.split('\t').collect();
                let Some(c) = build(file, &head, &row, single) else {
                    continue;
                };
                CTX.with(|x| x.set((single, kind(c.func), c.problem)));
                let result = if single {
                    call::<f32>(c.func, &c.args, &mut buf)
                } else {
                    call::<f64>(c.func, &c.args, &mut buf)
                };
                if matches!(result, Err(Fault::BadCall(_))) && c.error.is_some() {
                    continue; // a wrong list length: the wire has no such input, so no row
                }
                let (status, field) = match (&result, &c.error) {
                    (Ok(()), None) => (0, "-".to_string()),
                    (Err(Fault::Core(f)), Some(e))
                        if f.detail().code & 255 >= 1 && !e.is_empty() =>
                    {
                        (
                            f.detail().code,
                            String::from_utf8_lossy(
                                &f.detail()
                                    .field
                                    .iter()
                                    .map(|b| b.to_ne_bytes().first().copied().unwrap_or(0))
                                    .take_while(|b| *b != 0)
                                    .collect::<Vec<_>>(),
                            )
                            .into_owned(),
                        )
                    }
                    (r, e) => return Err(format!("{file} {line}: got {r:?}, row error {e:?}")),
                };
                let field = if field.is_empty() { "-".into() } else { field };
                writeln!(
                    out,
                    "R\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    if single { "f32" } else { "f64" },
                    c.func,
                    c.problem,
                    hex(&c.args),
                    hex(&buf),
                    status,
                    field
                )
                .map_err(|e| e.to_string())?;
                count += 1;
            }
        }
    }
    writeln!(out, "END {count}").map_err(|e| e.to_string())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_residual_dimensions_reach_the_core_in_both_precisions() {
        let mut checked = 0;
        for (_, text64, text32) in FILES.iter().take(1) {
            for (single, text) in [(false, text64), (true, text32)] {
                let mut lines = text.lines().filter(|line| !line.starts_with('#'));
                let head: Vec<_> = lines.next().unwrap().split('\t').collect();
                for line in lines {
                    let row: Vec<_> = line.split('\t').collect();
                    if !row.iter().any(|v| matches!(*v, "empty_r0" | "small_m")) {
                        continue;
                    }
                    let c = build("cases", &head, &row, single).unwrap();
                    let mut out = Vec::new();
                    let result = if single {
                        call::<f32>(c.func, &c.args, &mut out)
                    } else {
                        call::<f64>(c.func, &c.args, &mut out)
                    };
                    let Err(Fault::Core(fault)) = result else {
                        panic!("expected core input error for {line}: {result:?}");
                    };
                    assert_eq!(fault.detail().code & 255, 1);
                    assert!(out.is_empty());
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 6);
    }
}
