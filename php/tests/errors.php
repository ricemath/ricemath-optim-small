<?php
declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\OptimSmall\ErrorKind;
use RiceMath\OptimSmall\OptimSmall;
use RiceMath\OptimSmall\OptimSmallException;

/** Run the call and return the exception, or fail when there is none. */
function thrown(callable $call): OptimSmallException
{
    try {
        $call();
    } catch (OptimSmallException $e) {
        return $e;
    }
    check(false, 'no exception');
}

$e = thrown(static fn () => OptimSmall::choleskyFactor([1.0, 2.0, 2.0, 1.0], 2, [0.0]));
$ok = $e->kind === ErrorKind::NotPositiveDefinite;
check($ok, 'not positive definite: ' . $e->getMessage());

$e = thrown(static fn () => OptimSmall::golden(static fn (float $x): float => $x * $x, NAN, 1.0, null));
check($e->kind === ErrorKind::InvalidInput, 'invalid input kind: ' . $e->getMessage());
check($e->position !== null || $e->detail['reason'] !== '', 'the detail has a position or a reason');

$e = thrown(static fn () => OptimSmall::golden(static fn (float $x): float => $x * $x, 0.0, 1.0, ['max_evals' => 1]));
check($e->kind === ErrorKind::IterationLimit, 'iteration limit kind: ' . $e->getMessage());
check($e->partial !== null && is_array($e->partial->get('out')), 'the iteration limit has the best point');

$e = thrown(static fn () => OptimSmall::golden(static fn (float $x): float => $x, 0.0, 1.0, ['no_such_option' => 1]));
check($e->kind === ErrorKind::InvalidInput, 'unknown option');

// An exception of the callback is thrown to the caller after the C call.
try {
    OptimSmall::golden(static function (float $x): float {
        throw new LogicException('from the callback');
    }, 0.0, 1.0, null);
    check(false, 'the callback exception is lost');
} catch (LogicException $e) {
    check($e->getMessage() === 'from the callback', 'callback exception text');
}
check(ErrorKind::from(5) === ErrorKind::NullPointer, 'error kind 5');
echo "errors ok\n";
