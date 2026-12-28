<?php
declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\OptimSmall\OptimSmall;

// Replays the scalar rows of tests/fixtures/cases.tsv like the Java test, with the same tolerances.
const EPS = 2.220446049250313e-16;

/** The test problems of tools/oracle/formulas.py, for the rows that the Java test replays. */
function problem(string $name, float $x): float
{
    return match ($name) {
        'parabola' => ($x - 2) * ($x - 2),
        'cosine' => cos($x),
        'exp_lin' => exp($x) - 2 * $x,
        'recip' => $x + 1 / $x,
        'offset' => 1000 + ($x - 0.3) * ($x - 0.3),
        'far' => ($x - 1000.25) * ($x - 1000.25),
        'edge' => $x,
        default => NAN,
    };
}

function number(string $s): float
{
    return $s === '-' ? NAN : (float) $s;
}

$lines = file(repo_root() . '/tests/fixtures/cases.tsv', FILE_IGNORE_NEW_LINES) ?: [];
$rows = 0;
foreach ($lines as $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
        continue;
    }
    $c = explode("\t", $line);
    $scalar = $c[0] === 'golden' || $c[0] === 'brent_min';
    if (!$scalar || $c[11] !== '-' || is_nan(problem($c[1], 0.5))) {
        continue;
    }
    $xtol = number($c[6]);
    $ftol = number($c[7]);
    $options = [];
    if (!is_nan($xtol)) {
        $options['xtol_abs'] = $xtol;
        $options['xtol_rel'] = $xtol;
    }
    if (!is_nan($ftol)) {
        $options['ftol_abs'] = $ftol;
        $options['ftol_rel'] = $ftol;
    }
    if (!is_nan(number($c[8]))) {
        $options['max_evals'] = (int) number($c[8]);
    }
    $name = $c[1];
    $f = static fn (float $x): float => problem($name, $x);
    $call = $c[0] === 'golden' ? OptimSmall::golden(...) : OptimSmall::brentMin(...);
    $s = $call($f, number($c[3]), number($c[4]), $options)->get('out');
    $got = (int) $c[10] === 0 ? $s['x'] : $s['value'];
    $want = number($c[12]);
    $bound = number($c[15]) * number($c[16]) * ($c[14] === 'abs' ? 1.0 : EPS);
    check(abs($got - $want) <= $bound, "$line got $got want $want bound $bound");
    ++$rows;
}
check($rows > 20, "too few rows replayed: $rows");

// A property check of the matrix functions: the factor of [4 2; 2 3] has 2 in its first entry.
$a = OptimSmall::choleskyFactor([4.0, 2.0, 2.0, 3.0], 2, [0.0])->get('a');
check(abs($a[0] - 2) < 1e-12 && abs($a[2] - 1) < 1e-12, 'cholesky factor');
$b = OptimSmall::choleskySolve($a, 2, [8.0, 7.0])->get('b');
check(abs(4 * $b[0] + 2 * $b[1] - 8) < 1e-9 && abs(2 * $b[0] + 3 * $b[1] - 7) < 1e-9, 'cholesky solve');

// The float forms: the data file has f64 values only, so there is no f32 replay data.
$s = OptimSmall::goldenF32(static fn (float $x): float => ($x - 2) * ($x - 2), 0.0, 5.0, null)->get('out');
check(abs($s['x'] - 2.0) < 1e-3, 'golden f32 property check');
echo "NO REPLAY DATA (not a failure): every f32 function; tests/fixtures/cases.tsv holds f64 values only\n";
echo "NO REPLAY DATA (not a failure): functions other than golden, brent_min and the cholesky pair; the Java test replays no other row either\n";
echo "replay ok: $rows rows\n";
