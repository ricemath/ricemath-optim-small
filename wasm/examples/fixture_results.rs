//! Native results of supported base and matrix fixture rows: `R` lines, then `END <count>`.
//! Columns: type, function, problem, arguments, results (16 hex digits of `to_bits`), status, detail field.
use core::cell::Cell;
use core::ffi::CStr;
use ricemath_optim_small::{Float, Options};
use ricemath_optim_small_capi as c;
use ricemath_optim_small_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write;

macro_rules! precision { ($single:expr, $f:ident($($arg:expr),* $(,)?)) => {
    if $single { $f::<f32>($($arg),*) } else { $f::<f64>($($arg),*) }
}; }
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
        "quad_fit" | "circle" | "line" | "decay" | "gaussian" => 6,
        _ => 0,
    }
}
/// Model value and gradient of the weighted-fit problems at `t`.
fn wmodel<T: Float>(p: &str, x: &[T], t: T) -> (T, [T; 2]) {
    let (a, b) = (g(x, 0), g(x, 1));
    match p {
        "line" => (a + b * t, [T::ONE, t]),
        "decay" => {
            let e = (b * t).exp();
            (a * e, [e, a * t * e])
        }
        _ => {
            let d = t - b;
            let e = (-(d * d)).exp();
            (a * e, [e, T::TWO * a * d * e])
        }
    }
}
fn wtruth<T: Float>(p: &str) -> [T; 2] {
    let v = match p {
        "line" => [1.0, 2.0],
        "decay" => [2.0, -0.5],
        _ => [2.0, 1.0],
    };
    v.map(T::from_f64)
}
fn sq<T: Float>(x: T) -> T {
    x * x
}
fn scalar<T: Float>(p: &str, x: T) -> T {
    let c = T::from_f64;
    match p {
        "parabola" => sq(x - c(2.0)),
        "cosine" => x.cos(),
        "exp_lin" => x.exp() - c(2.0) * x,
        "recip" => x + c(1.0) / x,
        "offset" => c(1000.0) + sq(x - c(0.3)),
        "far" => sq(x - c(1000.25)),
        "edge" => x,
        _ => T::NAN,
    }
}
fn nvar<T: Float>(p: &str, x: &[T]) -> T {
    let c = T::from_f64;
    let (x0, x1, x2) = (g(x, 0), g(x, 1), g(x, 2));
    match p {
        "sphere3" => sq(x0 - c(1.0)) + sq(x1 + c(2.0)) + sq(x2 - c(0.5)),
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
            ("line" | "decay" | "gaussian", _) => {
                let (t, noise) = (t * T::HALF, (T::from_len(k % 3) - T::ONE) / c(16.0));
                wmodel(p, x, t).0 - (wmodel(p, &wtruth::<T>(p), t).0 + noise)
            }
            _ => T::NAN,
        };
    }
}
fn residual_values<T: Float>(p: &str, x: &[f64], m: usize) -> Vec<f64> {
    let x: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();
    let mut r = vec![T::ZERO; m];
    resid(p, &x, &mut r);
    r.into_iter().map(Float::to_f64).collect()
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
            "line" | "decay" | "gaussian" => {
                let [u, v] = wmodel(p, x, t * T::HALF).1;
                [u, v, T::NAN]
            }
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
extern "C" fn rm_optimsmall_host_call(slot: u32, x: f64) -> f64 {
    let (single, kind, p) = CTX.with(Cell::get);
    precision!(single, host(slot, x, kind, p))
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
struct Call {
    func: u32,
    args: Vec<f64>,
    problem: &'static str,
    error: Option<&'static str>,
}
macro_rules! cat { ($($v:expr),+ $(,)?) => {{
    let mut result = Vec::new(); $(result.extend($v);)+ result
}}; }
fn lens(v: &[f64]) -> Vec<f64> {
    cat!([count(v.len())], v)
}
fn build(head: &[&str], row: &[&'static str], single: bool) -> Option<Call> {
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
    let problem = get("problem");
    let o = precision!(single, row_options(&get));
    let mut x0 = list(get("x0"));
    if get("variant") == "empty_x" {
        x0.clear();
    }
    let error = (get("error") != "-").then(|| get("error"));
    let m = get("extra")
        .parse::<usize>()
        .unwrap_or_else(|_| rows_of(problem));
    let args = match name {
        "golden" | "brent_min" | "bracket_min" => {
            cat!([0.0, num(get("a")), num(get("b"))], o)
        }
        "nelder_mead" | "powell" => cat!([0.0], o, x0),
        "gradient_fd" | "gradient_richardson" | "hessian_fd" => cat!([0.0], x0),
        "jacobian_fd" => {
            let mut r0 = precision!(single, residual_values(problem, &x0, m));
            if get("variant") == "empty_r0" {
                r0.clear();
            }
            cat!([0.0], lens(&x0), r0)
        }
        "levenberg_marquardt" => cat!([0.0, 1.0, count(m)], o, x0),
        "levenberg_marquardt_fd" => cat!([0.0, count(m)], o, x0),
        _ => matrix_arguments(&get, &mut name, single)?,
    };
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
fn row_options<'a, T: Float>(get: &impl Fn(&str) -> &'a str) -> Vec<f64> {
    let o = Options::<T>::default();
    let defaults = [o.xtol_abs, o.xtol_rel, o.ftol_abs, o.ftol_rel, o.gtol];
    defaults
        .into_iter()
        .map(Float::to_f64)
        .chain([f64::from(o.max_iter), f64::from(o.max_evals)])
        .zip(["xtol", "xtol", "ftol", "ftol", "-", "-", "max_evals"])
        .map(|(value, field)| match get(field) {
            "-" => value,
            text => num(text),
        })
        .collect()
}
fn invoke(single: bool, func: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    precision!(single, call(func, args, out))
}
fn matrix_arguments<'a>(
    get: &impl Fn(&str) -> &'a str,
    name: &mut &str,
    single: bool,
) -> Option<Vec<f64>> {
    let extra = get("extra");
    let input = if extra == "-" { get("input") } else { extra };
    let parts: Vec<_> = input.split(';').collect();
    let p = |i: usize| parts.get(i).copied().unwrap_or("-");
    Some(match *name {
        "covariance" => cat!([num(p(0)), num(p(1)), num(p(3))], list(p(2))),
        "cholesky_solve" => {
            let mut l = Vec::new();
            let a = cat!([num(p(0))], list(p(1)));
            let r = invoke(single, 3, &a, &mut l);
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
    let text = v
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",");
    if text.is_empty() { "-".into() } else { text }
}
macro_rules! fixtures {
    ($($path:literal);* $(;)?) => {
        [$((include_str!(concat!("../../tests/", $path, ".tsv")),
            include_str!(concat!("../../tests/", $path, "_f32.tsv")))),*]
    };
}
const FILES: [(&str, &str); 3] = fixtures! {
    "fixtures/cases";
    "data/cholesky_extras";
    "data/covariance_extras";
};
fn entries() -> impl Iterator<Item = (bool, &'static str, Call)> {
    FILES
        .into_iter()
        .flat_map(|(a, b)| [(false, a), (true, b)])
        .flat_map(|(single, text)| {
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let head: Vec<_> = lines.next().unwrap_or("").split('\t').collect();
            lines.filter_map(move |line| {
                build(&head, &line.split('\t').collect::<Vec<_>>(), single)
                    .map(|c| (single, line, c))
            })
        })
}
fn additional() -> impl Iterator<Item = (bool, &'static str, Call)> {
    [false, true].into_iter().flat_map(|single| {
        let o = precision!(single, row_options(&|_| "-"));
        macro_rules! coverage { ($(($func:expr, $args:expr, $problem:expr, $error:expr)),* $(,)?) => {
            vec![$((single, "binding coverage", Call {
                func: $func, args: $args, problem: $problem, error: $error,
            })),*]
        }; }
        coverage![
            (12, vec![3.0], "-", None), (13, vec![3.0], "-", None),
            (14, vec![3.0, 2.0], "-", None), (25, vec![3.0, 2.0], "-", None),
            (15, vec![0.0; 4], "sphere3", None), (16, vec![0.0; 2], "parabola", None),
            (17, vec![0.0; 4], "sphere3", None),
            (24, cat!([0.0, 1.0, 2.0, 2.0, 1.0, 1.0], &o), "rosen_ls", Some("InvalidInput")),
            (26, cat!([0.0, 1.0, 2.0, 0.0, 1.0], &o), "rosen_ls", Some("InvalidInput")),
            (27, cat!([0.0], &o, [0.0, 0.0]), "sphere3", Some("InvalidInput")),
            (28, cat!([0.0], &o, [0.0, 0.0]), "sphere3", Some("InvalidInput")),
            (29, vec![], "-", None), (30, vec![513.0], "-", None),
            (31, vec![513.0], "-", None), (32, vec![], "-", None),
        ]
    })
}
fn execute(single: bool, c: &Call, buf: &mut Vec<f64>) -> Result<(), Fault> {
    ricemath_optim_small_wasm::set_native_host(rm_optimsmall_host_call);
    CTX.with(|x| x.set((single, kind(c.func), c.problem)));
    buf.clear();
    match c.func {
        29 => buf.extend(precision!(single, row_options(&|_| "-"))),
        30 => buf.push(f64::from(c::rm_optimsmall_error_kind(513))),
        31 | 32 => {
            let ptr = match c.func {
                31 => c::rm_optimsmall_error_kind_name(513),
                _ => c::rm_optimsmall_version(),
            };
            // SAFETY: metadata exports return static nul-terminated strings.
            let text = unsafe { CStr::from_ptr(ptr) };
            buf.extend(text.to_bytes().iter().copied().map(f64::from));
        }
        _ => return invoke(single, c.func, &c.args, buf),
    }
    Ok(())
}
fn run() -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    let details = std::env::args().any(|a| a == "--details");
    let mut count = 0_usize;
    let mut buf = Vec::new();
    let extra = additional().filter(|_| details);
    for (single, line, c) in entries().chain(extra) {
        let result = execute(single, &c, &mut buf);
        if matches!(result, Err(Fault::BadCall(_))) && c.error.is_some() {
            continue; // caller buffer lengths need the wire extension
        }
        let kinds = "-,InvalidInput,NonFiniteValue,IterationLimit,NotPositiveDefinite";
        let (status, field) = match (&result, &c.error) {
            (Ok(()), None) => (0, "-".to_string()),
            (Err(Fault::Core(f) | Fault::Batch(f, _)), Some(e))
                if e.split(':').next()
                    == kinds
                        .split(',')
                        .nth(usize::try_from(f.detail().code & 255).unwrap_or(0)) =>
            {
                let detail = f.detail();
                // SAFETY: detail.field is a live, nul-terminated C character array.
                let field = unsafe { CStr::from_ptr(detail.field.as_ptr()) };
                (detail.code, field.to_string_lossy().into_owned())
            }
            (r, e) => return Err(format!("{line}: got {r:?}, row error {e:?}")),
        };
        let field = if field.is_empty() { "-".into() } else { field };
        let (ty, id, problem) = (if single { "f32" } else { "f64" }, c.func, c.problem);
        let (args, values) = (hex(&c.args), hex(&buf));
        let tail = if details {
            let meta = "options_default,error_kind,error_kind_name,version".split(',');
            // Ids 29 to 32 of this table are the four meta calls; the wire names of the
            // calibration curve functions (29 and up) are not in the MATLAB replay.
            let name = FUNCTION_NAMES
                .iter()
                .take(29)
                .filter_map(|n| n.to_str().ok())
                .chain(meta)
                .nth(usize::try_from(c.func).unwrap_or(usize::MAX))
                .unwrap_or("unknown");
            let detail = if let Err(Fault::Core(f) | Fault::Batch(f, _)) = &result {
                let d = f.detail();
                // SAFETY: the C detail contains a nul-terminated reason array.
                let reason = unsafe { CStr::from_ptr(d.reason.as_ptr()) };
                let counts = [u64::from(d.set), d.expected, d.found, d.index]
                    .map(|n| n.to_string())
                    .join("\t");
                let values = hex(&[d.expected_value, d.found_value]).replace(',', "\t");
                format!("{counts}\t{values}\t{}", reason.to_string_lossy())
            } else {
                "0\t0\t0\t0\t0000000000000000\t0000000000000000\t-".into()
            };
            format!("\t{detail}\t{name}")
        } else {
            String::new()
        };
        writeln!(
            out,
            "R\t{ty}\t{id}\t{problem}\t{args}\t{values}\t{status}\t{field}{tail}"
        )
        .map_err(|e| e.to_string())?;
        count += 1;
    }
    writeln!(out, "END {count}").map_err(|e| e.to_string())
}
fn callback_source() -> String {
    let text = include_str!("fixture_results.rs");
    let (_, body) = text.split_once("const EXP_Y").unwrap_or_default();
    let (body, _) = body.split_once("std::thread_local!").unwrap_or_default();
    [
        "use ricemath_optim_small::Float; use core::ffi::CStr;\nconst EXP_Y",
        body,
        r#"fn evaluate<T: Float>(p: &str, mode: u32, x: &[f64], out: &mut [f64]) {
 let x: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();
 let mut y = vec![T::ZERO; out.len()];
 match mode { 1 => resid(p, &x, &mut y), 2 => jac(p, &x, &mut y),
 3 => y[0] = T::from_len(rows_of(p)),
 _ => y[0] = if x.len()==1 {scalar(p,x[0])} else {nvar(p,&x)} }
 for (a,b) in out.iter_mut().zip(y) { *a=b.to_f64(); }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn replay(p: *const core::ffi::c_char, mode: u32,
 single: i32, x: *const f64, n: usize, out: *mut f64, m: usize) {
 // SAFETY: the gateway owns the C string and both arrays.
 let p = unsafe { CStr::from_ptr(p).to_str().unwrap() };
 // SAFETY: the gateway owns disjoint arrays of n readable and m writable elements.
 let (x,out) = unsafe {
   (std::slice::from_raw_parts(x,n), std::slice::from_raw_parts_mut(out,m)) };
 if single != 0 {evaluate::<f32>(p,mode,x,out)} else {evaluate::<f64>(p,mode,x,out)}
}
"#,
    ]
    .concat()
}
fn main() -> Result<(), String> {
    if std::env::args().any(|a| a == "--callback-source") {
        return write!(std::io::stdout().lock(), "{}", callback_source())
            .map_err(|e| e.to_string());
    }
    run()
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

    fn numbers(text: &str) -> Vec<f64> {
        list(text)
    }
    type Row = std::collections::BTreeMap<&'static str, &'static str>;
    fn rows(text: &'static str) -> Vec<Row> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let head: Vec<_> = lines.next().unwrap_or("").split('\t').collect();
        lines
            .map(|l| head.iter().copied().zip(l.split('\t')).collect())
            .collect()
    }
    /// Options of a data row: the type defaults, then the row tolerances.
    fn options_of(single: bool, r: &Row, xtol: Option<f64>) -> Vec<f64> {
        let mut o = precision!(single, row_options(&|_| "-"));
        let tol = xtol.or_else(|| r.get("xtol").filter(|t| **t != "-").map(|t| num(t)));
        if let Some(t) = tol {
            o[0] = t;
            o[1] = t;
        }
        if let Some(t) = r.get("ftol").filter(|t| **t != "-" && **t != "0") {
            o[2] = num(t);
            o[3] = num(t);
        }
        o
    }
    /// Run one call and return its output, or the field of the core fault.
    fn run_call(
        single: bool,
        func: u32,
        problem: &'static str,
        args: Vec<f64>,
    ) -> Result<Vec<f64>, String> {
        let mut out = Vec::new();
        let c = Call {
            func,
            args,
            problem,
            error: None,
        };
        match execute(single, &c, &mut out) {
            Ok(()) => Ok(out),
            Err(Fault::Core(f) | Fault::Batch(f, _)) => {
                let d = f.detail();
                // SAFETY: detail.field is a live, nul-terminated C character array.
                let field = unsafe { CStr::from_ptr(d.field.as_ptr()) };
                Err(format!("{}:{}", d.code & 255, field.to_string_lossy()))
            }
            Err(Fault::BadCall(_)) => Err("wire".to_string()),
        }
    }
    fn within(label: &str, actual: f64, r: &Row) {
        let n = |k: &str| num(r[k]);
        let bound = n("scale") * n("k");
        assert!(
            (actual - n("o")).abs() <= bound,
            "{label}: {actual} vs {}",
            r["o"]
        );
        if r.contains_key("x") {
            assert!(
                (actual - n("x")).abs() <= bound + (n("x") - n("o")).abs(),
                "{label}: route X"
            );
        }
    }
    fn evals_ok(r: &Row, got: f64) {
        let e = num(r["evals"]);
        assert!(
            got <= (2.0 * e).max(e + 30.0),
            "evaluations {got} for mirror {e}"
        );
    }
    /// Output layout of a minimum: value, iterations, evaluations, jacobians, stop, then x.
    fn check_fit(label: &str, out: &[f64], r: &Row, index: usize, value_at: usize) {
        evals_ok(r, out[2]);
        if r.get("variant") == Some(&"evaluations") {
            return;
        }
        let actual = if index == value_at {
            out[0]
        } else {
            out[5 + index]
        };
        within(label, actual, r);
    }

    #[test]
    fn extension_fits_meet_oracle_bounds_in_both_precisions() {
        let (mut fits, mut errors) = (0, 0);
        let data = [
            (
                false,
                include_str!("../../tests/data/lm_weighted.tsv"),
                24_u32,
            ),
            (
                true,
                include_str!("../../tests/data/lm_weighted_f32.tsv"),
                24,
            ),
            (false, include_str!("../../tests/data/lm_robust.tsv"), 26),
            (true, include_str!("../../tests/data/lm_robust_f32.tsv"), 26),
            (false, include_str!("../../tests/data/nm_bounded.tsv"), 27),
            (
                true,
                include_str!("../../tests/data/nm_bounded_f32.tsv"),
                27,
            ),
            (
                false,
                include_str!("../../tests/data/powell_bounded.tsv"),
                28,
            ),
            (
                true,
                include_str!("../../tests/data/powell_bounded_f32.tsv"),
                28,
            ),
        ];
        for (single, text, func) in data {
            for r in rows(text) {
                let problem = r["problem"];
                let label = format!(
                    "{func} {single} {problem} {}",
                    r.get("variant").unwrap_or(&"-")
                );
                let (args, index, value_at, field) = match func {
                    24 => {
                        let w = numbers(r["weights"]);
                        let o = options_of(single, &r, None);
                        (
                            cat!([0.0, 1.0, 6.0], lens(&w), o, numbers(r["x0"])),
                            r["index"].parse().unwrap_or(0),
                            2,
                            "weights",
                        )
                    }
                    26 => {
                        if r["outliers"] == "2" || !matches!(problem, "exp_fit" | "quad_fit") {
                            continue; // outlier shifts and the circle problem are replayed through the C boundary
                        }
                        let loss = ["linear", "soft_l1", "huber", "cauchy", "arctan"]
                            .iter()
                            .position(|l| *l == r["loss"])
                            .unwrap();
                        let tol = if single { 1e-4 } else { 1e-9 };
                        let mut o = options_of(single, &r, Some(tol));
                        o[3] = tol;
                        let x0 = if problem == "exp_fit" {
                            vec![1.0, -0.1]
                        } else {
                            vec![1.0, 0.5, 0.25]
                        };
                        let m = count(rows_of(problem));
                        let index = r["i"].parse().unwrap();
                        (
                            cat!([0.0, 1.0, m, count(loss), num(r["f_scale"])], o, x0.clone()),
                            index,
                            x0.len(),
                            "f_scale",
                        )
                    }
                    _ => {
                        let x = numbers(r["x0"]);
                        let o = options_of(single, &r, None);
                        let full = cat!(
                            [0.0],
                            o,
                            lens(&x),
                            lens(&numbers(r["lower"])),
                            numbers(r["upper"])
                        );
                        let field = r["error"].strip_prefix("InvalidInput:").unwrap_or("-");
                        (
                            full,
                            r.get("index").and_then(|i| i.parse().ok()).unwrap_or(0),
                            99,
                            field,
                        )
                    }
                };
                match run_call(single, func, problem_static(problem), args) {
                    Ok(out) => {
                        assert_eq!(r["error"], "-", "{label}: expected an error");
                        let value_at = if r.get("variant") == Some(&"f") {
                            index
                        } else {
                            value_at
                        };
                        check_fit(&label, &out, &r, index, value_at);
                        fits += 1;
                    }
                    Err(found) => {
                        assert_ne!(r["error"], "-", "{label}: {found}");
                        // Caller buffer lengths need the wire extension: the wire rejects them first.
                        if found != "wire" {
                            assert_eq!(found, format!("1:{field}"), "{label}");
                            errors += 1;
                        }
                    }
                }
            }
        }
        assert!(fits > 100, "{fits} fits");
        assert!(errors > 5, "{errors} errors");
    }
    fn problem_static(p: &str) -> &'static str {
        [
            "sphere3",
            "rosenbrock",
            "beale",
            "booth",
            "ellipse4",
            "exp_fit",
            "quad_fit",
            "line",
            "decay",
            "gaussian",
        ]
        .into_iter()
        .find(|n| *n == p)
        .unwrap_or("-")
    }
}
