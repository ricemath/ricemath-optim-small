//! Native results of supported base and matrix fixture rows: `R` lines, then `END <count>`.
//! Columns: type, function, problem, arguments, results (16 hex digits of `to_bits`), status, detail field.
use core::cell::Cell;
use ricemath_optim_small::{Float, Options};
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
        "quad_fit" | "circle" => 6,
        _ => 0,
    }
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
// Additional calls in the detail stream cover every binding, including functions without fixtures.
fn additional() -> Vec<(bool, &'static str, Call)> {
    [false, true]
        .into_iter()
        .flat_map(|single| {
            let o = precision!(single, row_options(&|_| "-"));
            let cases = vec![
                (12, vec![3.0], "-", None),
                (13, vec![3.0], "-", None),
                (14, vec![3.0, 2.0], "-", None),
                (25, vec![3.0, 2.0], "-", None),
                (15, vec![0.0, 0.0, 0.0, 0.0], "sphere3", None),
                (16, vec![0.0, 0.0], "parabola", None),
                (17, vec![0.0, 0.0, 0.0, 0.0], "sphere3", None),
                (
                    24,
                    cat!([0.0, 1.0, 2.0, 2.0, 1.0, 1.0], &o),
                    "rosen_ls",
                    Some("InvalidInput"),
                ),
                (
                    26,
                    cat!([0.0, 1.0, 2.0, 0.0, 1.0], &o),
                    "rosen_ls",
                    Some("InvalidInput"),
                ),
                (
                    27,
                    cat!([0.0], &o, [0.0, 0.0]),
                    "sphere3",
                    Some("InvalidInput"),
                ),
                (
                    28,
                    cat!([0.0], &o, [0.0, 0.0]),
                    "sphere3",
                    Some("InvalidInput"),
                ),
                (29, vec![], "-", None),
                (30, vec![513.0], "-", None),
                (31, vec![513.0], "-", None),
                (32, vec![], "-", None),
            ];
            cases.into_iter().map(move |(func, args, problem, error)| {
                (
                    single,
                    "binding coverage",
                    Call {
                        func,
                        args,
                        problem,
                        error,
                    },
                )
            })
        })
        .collect()
}
fn execute(single: bool, c: &Call, buf: &mut Vec<f64>) -> Result<(), Fault> {
    CTX.with(|x| x.set((single, kind(c.func), c.problem)));
    if c.func < 29 {
        return invoke(single, c.func, &c.args, buf);
    }
    buf.clear();
    match c.func {
        29 => {
            buf.extend(precision!(single, row_options(&|_| "-")));
        }
        30 => buf.push(f64::from(
            ricemath_optim_small_capi::rm_optimsmall_error_kind(513),
        )),
        31 | 32 => {
            let ptr = if c.func == 31 {
                ricemath_optim_small_capi::rm_optimsmall_error_kind_name(513)
            } else {
                ricemath_optim_small_capi::rm_optimsmall_version()
            };
            // SAFETY: these metadata exports return live static nul-terminated strings.
            buf.extend(
                unsafe { core::ffi::CStr::from_ptr(ptr) }
                    .to_bytes()
                    .iter()
                    .map(|b| f64::from(*b)),
            );
        }
        _ => return Err(Fault::BadCall("unknown coverage function")),
    }
    Ok(())
}
fn run() -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    let details = std::env::args().any(|a| a == "--details");
    let mut count = 0_usize;
    let mut buf = Vec::new();
    let extra = if details { additional() } else { Vec::new() };
    for (single, line, c) in entries().chain(extra) {
        let result = execute(single, &c, &mut buf);
        if matches!(result, Err(Fault::BadCall(_))) && c.error.is_some() {
            continue; // caller buffer lengths need the wire extension
        }
        let kinds = "-,InvalidInput,NonFiniteValue,IterationLimit,NotPositiveDefinite";
        let (status, field) = match (&result, &c.error) {
            (Ok(()), None) => (0, "-".to_string()),
            (Err(Fault::Core(f)), Some(e))
                if e.split(':').next()
                    == kinds
                        .split(',')
                        .nth(usize::try_from(f.detail().code & 255).unwrap_or(0)) =>
            {
                let detail = f.detail();
                // SAFETY: detail.field is a live, nul-terminated C character array.
                let field = unsafe { core::ffi::CStr::from_ptr(detail.field.as_ptr()) };
                (detail.code, field.to_string_lossy().into_owned())
            }
            (r, e) => return Err(format!("{line}: got {r:?}, row error {e:?}")),
        };
        let detail = match &result {
            Err(Fault::Core(f)) => {
                let d = f.detail();
                // SAFETY: the C detail contains a nul-terminated reason array.
                let reason = unsafe { core::ffi::CStr::from_ptr(d.reason.as_ptr()) };
                format!(
                    "{}\t{}\t{}\t{}\t{:016x}\t{:016x}\t{}",
                    d.set,
                    d.expected,
                    d.found,
                    d.index,
                    d.expected_value.to_bits(),
                    d.found_value.to_bits(),
                    reason.to_string_lossy()
                )
            }
            _ => "0\t0\t0\t0\t0000000000000000\t0000000000000000\t-".into(),
        };
        let field = if field.is_empty() { "-".into() } else { field };
        let (ty, id, problem) = (if single { "f32" } else { "f64" }, c.func, c.problem);
        let (args, values) = (hex(&c.args), hex(&buf));
        let tail = if details {
            let name = usize::try_from(c.func)
                .ok()
                .and_then(|id| FUNCTION_NAMES.get(id))
                .and_then(|name| name.to_str().ok())
                .or_else(|| {
                    const META: [&str; 4] = [
                        "options_default",
                        "error_kind",
                        "error_kind_name",
                        "version",
                    ];
                    c.func
                        .checked_sub(29)
                        .and_then(|id| usize::try_from(id).ok())
                        .and_then(|id| META.get(id).copied())
                })
                .unwrap_or("unknown");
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
    let source = text.split("fn count(").next().unwrap_or("");
    let mut source = source
        .replace(
            "use ricemath_optim_small::{Float, Options};",
            "use ricemath_optim_small::Float;",
        )
        .replace(
            "use ricemath_optim_small_wasm::{FUNCTION_NAMES, Fault, call};",
            "",
        )
        .replace("use std::io::Write;", "")
        .replace("fn rows_of", "pub fn rows_of")
        .replace("fn residual_values", "pub fn residual_values");
    source.push_str(
        r#"
fn evaluate<T: Float>(p: &str, mode: u32, x: &[f64], out: &mut [f64]) {
 let x: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();
 let mut y = vec![T::ZERO; out.len()];
 match mode { 1 => resid(p, &x, &mut y), 2 => jac(p, &x, &mut y),
 _ => y[0] = if x.len()==1 {scalar(p,x[0])} else {nvar(p,&x)} }
 for (a,b) in out.iter_mut().zip(y) { *a=b.to_f64(); }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn replay(p: *const core::ffi::c_char, mode: u32,
 single: i32, x: *const f64, n: usize, out: *mut f64, m: usize) {
 // SAFETY: the gateway owns the C string and both arrays.
 let p = unsafe { core::ffi::CStr::from_ptr(p).to_str().unwrap() };
 // SAFETY: x and out have n and m elements, owned by the gateway.
 let (x,out) = unsafe { (std::slice::from_raw_parts(x,n),
 std::slice::from_raw_parts_mut(out,m)) };
 if single != 0 {evaluate::<f32>(p,mode,x,out)}
 else {evaluate::<f64>(p,mode,x,out)}
}
"#,
    );
    source
}
fn main() -> Result<(), String> {
    if std::env::args().any(|a| a == "--callback-source") {
        return std::io::stdout()
            .lock()
            .write_all(callback_source().as_bytes())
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
}
