//! Native results of every fixture row through the numbered calls: one `R` line per row, then `END <count>`.
//! Columns: type, function, problem, arguments, results (16 hex digits of `to_bits`), status, detail field.
use core::cell::Cell;
use ricemath_optim_small::{Float, Options};
use ricemath_optim_small_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write;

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

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(0))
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
struct Call<'a> {
    func: u32,
    args: Vec<f64>,
    problem: &'a str,
    error: Option<String>,
}
macro_rules! cat { ($($v:expr),+ $(,)?) => {{
    let mut result = Vec::new(); $(result.extend($v);)+ result
}}; }
fn lens(v: &[f64]) -> Vec<f64> {
    cat!([f64::from(u32::try_from(v.len()).unwrap_or(0))], v)
}
fn build(file: &str, head: &[&str], row: &[&'static str], single: bool) -> Option<Call<'static>> {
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
    let problem = get("problem");
    let o = row_options(&get, single);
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
    let args = arguments(&get, &mut name, problem, single, o, x0)?;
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
fn row_options<'a>(get: &impl Fn(&str) -> &'a str, single: bool) -> [f64; 7] {
    let mut o = if single {
        defaults::<f32>()
    } else {
        defaults::<f64>()
    };
    for (value, field) in o
        .iter_mut()
        .zip(["xtol", "xtol", "ftol", "ftol", "-", "-", "max_evals"])
    {
        if get(field) != "-" {
            *value = num(get(field));
        }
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
) -> Option<Vec<f64>> {
    let m = get("extra")
        .parse::<usize>()
        .unwrap_or_else(|_| rows_of(problem));
    let args = match *name {
        "golden" | "brent_min" | "bracket_min" => {
            cat!([0.0, num(get("a")), num(get("b"))], o)
        }
        "nelder_mead" | "powell" => cat!([0.0], o, x0),
        "gradient_fd" | "gradient_richardson" | "hessian_fd" => cat!([0.0], x0),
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
            cat!([0.0], lens(&x0), r0)
        }
        "levenberg_marquardt" => cat!([0.0, 1.0, count(m)], o, x0),
        "levenberg_marquardt_fd" => cat!([0.0, count(m)], o, x0),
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
    Some(match *name {
        "covariance" => cat!([num(p(0)), num(p(1)), num(p(3))], list(p(2))),
        "cholesky_solve" => {
            let mut l = Vec::new();
            let a = cat!([num(p(0))], list(p(1)));
            let r = if single {
                call::<f32>(3, &a, &mut l)
            } else {
                call::<f64>(3, &a, &mut l)
            };
            if r.is_err() {
                *name = "cholesky_factor";
                a
            } else {
                cat!([num(p(0))], lens(&l), list(p(2)))
            }
        }
        "cholesky_logdet" | "cholesky_inverse" | "standard_errors" | "correlation" => {
            cat!([num(p(0))], list(p(1)))
        }
        "cholesky_rank1_update" => cat!([num(p(0))], lens(&list(p(1))), list(p(2))),
        "covariance_unscaled" => cat!([num(p(0)), num(p(1))], list(p(2))),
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
macro_rules! fixtures {
    ($($name:literal, $path:literal);* $(;)?) => {
        [$(($name, include_str!(concat!("../../tests/", $path, ".tsv")),
            include_str!(concat!("../../tests/", $path, "_f32.tsv")))),*]
    };
}
const FILES: [(&str, &str, &str); 5] = fixtures! {
    "cases", "fixtures/cases";
    "cholesky_extras", "data/cholesky_extras";
    "covariance_extras", "data/covariance_extras";
    "rich", "data/gradient_richardson";
    "hessian", "data/hessian_fd";
};
fn entries() -> impl Iterator<Item = (bool, &'static str, Call<'static>)> {
    FILES.into_iter().flat_map(|(file, text64, text32)| {
        [(false, text64), (true, text32)]
            .into_iter()
            .flat_map(move |(single, text)| {
                let mut lines = text.lines().filter(|l| !l.starts_with('#'));
                let head: Vec<_> = lines.next().unwrap_or("").split('\t').collect();
                lines.filter_map(move |line| {
                    build(file, &head, &line.split('\t').collect::<Vec<_>>(), single)
                        .map(|c| (single, line, c))
                })
            })
    })
}
fn execute(single: bool, c: &Call<'static>, buf: &mut Vec<f64>) -> Result<(), Fault> {
    CTX.with(|x| x.set((single, kind(c.func), c.problem)));
    if single {
        call::<f32>(c.func, &c.args, buf)
    } else {
        call::<f64>(c.func, &c.args, buf)
    }
}
fn run() -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    let mut count = 0_usize;
    let mut buf = Vec::new();
    for (single, line, c) in entries() {
        let result = execute(single, &c, &mut buf);
        if matches!(result, Err(Fault::BadCall(_))) && c.error.is_some() {
            continue; // caller buffer lengths need the wire extension
        }
        let (status, field) = match (&result, &c.error) {
            (Ok(()), None) => (0, "-".to_string()),
            (Err(Fault::Core(f)), Some(e)) if !e.is_empty() => {
                let detail = f.detail();
                // SAFETY: detail.field is a live, nul-terminated C character array.
                let field = unsafe { core::ffi::CStr::from_ptr(detail.field.as_ptr()) };
                (detail.code, field.to_string_lossy().into_owned())
            }
            (r, e) => return Err(format!("{line}: got {r:?}, row error {e:?}")),
        };
        let field = if field.is_empty() { "-".into() } else { field };
        let (ty, id, problem) = (if single { "f32" } else { "f64" }, c.func, c.problem);
        writeln!(
            out,
            "R\t{ty}\t{id}\t{problem}\t{}\t{}\t{status}\t{field}",
            hex(&c.args),
            hex(&buf)
        )
        .map_err(|e| e.to_string())?;
        count += 1;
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
        for (single, line, c) in entries().filter(|(_, line, _)| {
            line.split('\t')
                .any(|v| matches!(v, "empty_r0" | "small_m"))
        }) {
            let mut out = Vec::new();
            let result = execute(single, &c, &mut out);
            let Err(Fault::Core(fault)) = result else {
                panic!("expected core input error for {line}: {result:?}");
            };
            assert_eq!(fault.detail().code & 255, 1);
            assert!(out.is_empty());
            checked += 1;
        }
        assert_eq!(checked, 6);
    }
}
