<?php
declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\OptimSmall\ErrorKind;
use RiceMath\OptimSmall\Native;
use RiceMath\OptimSmall\OptimSmall;
use RiceMath\OptimSmall\OptimSmallException;

$good = getenv('RICEMATH_OPTIM_SMALL_LIB');
check($good !== false && $good !== '', 'RICEMATH_OPTIM_SMALL_LIB is not set');

// A wrong path in the variable: the exception names each place that was tried, the variable first.
putenv('RICEMATH_OPTIM_SMALL_LIB=/nonexistent/place/libricemath_optim_small_capi.so');
Native::reset();
try {
    OptimSmall::version();
    check(false, 'the loader accepted a wrong path');
} catch (OptimSmallException $e) {
    check($e->kind === ErrorKind::Library, 'library error kind');
    $tried = Native::tried();
    check($tried[0] === '/nonexistent/place/libricemath_optim_small_capi.so', 'the variable is tried first');
    check(str_contains($e->getMessage(), $tried[0]), 'the message names the variable path');
    check(str_contains($e->getMessage(), 'libricemath_optim_small_capi.so'), 'the message names the system name');
    check(count($tried) >= 2, 'the system search is tried');
}

// A good path loads.
putenv('RICEMATH_OPTIM_SMALL_LIB=' . $good);
Native::reset();
check(OptimSmall::version() !== '', 'version after a good load');
check(Native::tried()[0] === $good, 'the good path is the first place');
echo "loader ok\n";
