//! Batch calls against the plain functions: the same bits, the first bad row, the length errors.
use ricemath_optim_small::Error;
use ricemath_optim_small::batch::{BatchError, curve_inverse_batch, curve_value_batch};
use ricemath_optim_small::calibration::{Curve, curve_inverse, curve_value};

const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];
const CURVES: [(Curve, &[f64]); 3] = [
    (Curve::Logistic4, &[2.0, 1.5, 0.25, 0.5]),
    (Curve::Logistic5, &[2.0, 1.5, 0.25, 0.5, 1.5]),
    (Curve::MichaelisMenten, &[3.0, 0.75]),
];

/// A table of `n` concentrations from the integers (no typed reference value).
fn xs(n: usize) -> Vec<f64> {
    (0..u32::try_from(n).unwrap())
        .map(|i| 0.003 * (f64::from(i) + 1.0) + 0.1)
        .collect()
}

type Plain = fn(Curve, &[f64], f64) -> Result<f64, Error<f64>>;
type Batch = fn(Curve, &[f64], &[f64], &mut [f64]) -> Result<(), BatchError>;

/// The bits that the plain function gives, NaN for an error, and the first bad index.
fn expected(
    plain: Plain,
    curve: Curve,
    p: &[f64],
    input: &[f64],
) -> (Vec<u64>, Option<(usize, Error<f64>)>) {
    let mut first = None;
    let bits = input
        .iter()
        .enumerate()
        .map(|(i, &v)| match plain(curve, p, v) {
            Ok(r) => r.to_bits(),
            Err(e) => {
                first.get_or_insert((i, e));
                f64::NAN.to_bits()
            }
        })
        .collect();
    (bits, first)
}

fn same_bits(plain: Plain, batch: Batch, input: &[f64]) {
    for (curve, p) in CURVES {
        let (want, first) = expected(plain, curve, p, input);
        let mut out = vec![1.0; input.len()];
        let got = batch(curve, p, input, &mut out);
        let bits: Vec<u64> = out.iter().map(|v| v.to_bits()).collect();
        assert_eq!(bits, want, "curve {curve:?}, length {}", input.len());
        match (got, first) {
            (Ok(()), None) => {}
            (Err(e), Some((i, error))) => assert_eq!((e.index, e.error), (i, error)),
            (got, first) => panic!("result {got:?} against {first:?}"),
        }
    }
}

fn values_of_each_length(plain: Plain, batch: Batch, make: fn(usize) -> Vec<f64>) {
    for n in LENGTHS {
        same_bits(plain, batch, &make(n));
    }
}

fn inverse_input(n: usize) -> Vec<f64> {
    // Responses from the plain value function, so that each one has an inverse.
    xs(n)
        .iter()
        .map(|&x| curve_value(Curve::MichaelisMenten, &[3.0, 0.75], x).unwrap() * 0.5)
        .collect()
}

#[test]
fn value_batch_has_the_bits_of_the_plain_function_for_each_length() {
    values_of_each_length(curve_value, curve_value_batch, xs);
}

#[test]
fn inverse_batch_has_the_bits_of_the_plain_function_for_each_length() {
    values_of_each_length(curve_inverse, curve_inverse_batch, inverse_input);
}

fn with_bad(make: fn(usize) -> Vec<f64>, bad: f64) -> Vec<f64> {
    let mut v = make(65);
    v[33] = bad;
    v
}

#[test]
fn a_nan_an_infinity_and_an_invalid_input_spoil_one_element_only() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0e300] {
        same_bits(curve_value, curve_value_batch, &with_bad(xs, bad));
        same_bits(
            curve_inverse,
            curve_inverse_batch,
            &with_bad(inverse_input, bad),
        );
    }
    let mut out = vec![0.0; 65];
    let p = [2.0, 1.5, 0.25, 0.5];
    let e = curve_value_batch(Curve::Logistic4, &p, &with_bad(xs, f64::NAN), &mut out).unwrap_err();
    assert_eq!(e.index, 33);
    assert!(out[33].is_nan());
    assert_eq!(out.iter().filter(|v| v.is_nan()).count(), 1);
}

#[test]
fn the_first_bad_index_is_returned_when_two_rows_are_bad() {
    let mut x = xs(10);
    x[7] = f64::NAN;
    x[4] = f64::NAN;
    let mut out = [0.0; 10];
    let p = [2.0, 1.5, 0.25, 0.5];
    let e = curve_value_batch(Curve::Logistic4, &p, &x, &mut out).unwrap_err();
    assert_eq!(e.index, 4);
    assert!(out[4].is_nan() && out[7].is_nan() && out[5].is_finite());
}

#[test]
fn a_bad_parameter_slice_gives_nan_everywhere_and_the_plain_error() {
    let x = xs(3);
    let mut out = [0.0; 3];
    let e = curve_value_batch(Curve::Logistic4, &[1.0], &x, &mut out).unwrap_err();
    assert_eq!(Err(e.error), curve_value(Curve::Logistic4, &[1.0], x[0]));
    assert_eq!(e.index, 0);
    assert!(out.iter().all(|v| v.is_nan()));
}

#[test]
fn a_length_error_writes_nothing_and_names_the_result_slice() {
    let p = [2.0, 1.5, 0.25, 0.5];
    for (n_in, n_out) in [(3, 2), (2, 3), (1, 0), (0, 1)] {
        let mut out = vec![7.0; n_out];
        let batch: [Batch; 2] = [curve_value_batch, curve_inverse_batch];
        for call in batch {
            let e = call(Curve::Logistic4, &p, &xs(n_in), &mut out).unwrap_err();
            assert_eq!(e.index, usize::MAX);
            assert!(matches!(e.error, Error::InvalidInput { name: "out", .. }));
            assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
        }
    }
}

#[test]
fn the_benchmark_page_gives_a_decision_and_a_reason_for_each_chosen_function() {
    // The crate file that users get has no docs/ folder: read the page at run time.
    let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/benchmarks.md");
    let Ok(text) = std::fs::read_to_string(&page) else {
        println!("no docs/benchmarks.md here: the page test is skipped");
        return;
    };
    for name in ["curve_value_batch", "curve_inverse_batch"] {
        let row = text
            .lines()
            .find(|l| l.starts_with(&format!("| `{name}` | ")))
            .unwrap_or_else(|| panic!("no decision row for {name}"));
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        assert!(
            cells[2] == "yes" || cells[2] == "no",
            "{name}: the decision"
        );
        assert!(cells[3].len() > 20, "{name}: the reason");
    }
}
