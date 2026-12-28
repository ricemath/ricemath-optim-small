<?php
declare(strict_types=1);

require __DIR__ . '/common.php';

// Every function of the C headers needs a call in the wrapper or a line in not-in-this-package.tsv.

/** @return list<string> the function names declared in the header text */
function header_functions(string $text): array
{
    $text = (string) preg_replace('~/\*.*?\*/~s', '', $text);
    preg_match_all('/^(?:int32_t|size_t|const char \*|double|float|void)\s+(rm_optimsmall_\w+)\(/m', $text, $m);
    return array_values(array_unique($m[1]));
}

/** @return list<string> the names that have no call and no reason */
function missing_functions(array $names, string $wrapper, array $excused): array
{
    $out = [];
    foreach ($names as $name) {
        if (!str_contains($wrapper, "Native::call('$name',") && !isset($excused[$name])) {
            $out[] = $name;
        }
    }
    return $out;
}

$names = [];
foreach (glob(repo_root() . '/capi/include/*.h') ?: [] as $file) {
    $names = array_merge($names, header_functions((string) file_get_contents($file)));
}
check($names !== [], 'no function name found in the C headers');

$excused = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if ($line[0] !== '#') {
        $parts = explode("\t", $line, 2);
        check(count($parts) === 2 && trim($parts[1]) !== '', "tsv line without a reason: $line");
        $excused[$parts[0]] = $parts[1];
    }
}
$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/OptimSmall.php');
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$missing = missing_functions($names, $wrapper, $excused);
check($missing === [], 'function without a PHP call and without a reason: ' . implode(', ', $missing));

// The check itself: a function that nobody wrote must be found and named.
$probe = missing_functions([...$names, 'rm_optimsmall_probe_function'], $wrapper, $excused);
check($probe === ['rm_optimsmall_probe_function'], 'the coverage check does not find a missing function');

// Each wrapped function is on the page.
foreach ($names as $name) {
    if (!isset($excused[$name])) {
        check(str_contains($page, '`' . $name . '`'), "function not on the page: $name");
    }
}
// Each method exists in the class.
foreach ($names as $name) {
    if (!isset($excused[$name])) {
        $parts = explode('_', substr($name, strlen('rm_optimsmall_')));
        $method = array_shift($parts) . implode('', array_map('ucfirst', $parts));
        check(method_exists(RiceMath\OptimSmall\OptimSmall::class, $method), "no method $method");
    }
}
echo 'coverage ok: ' . count($names) . ' functions in the headers, ' . count($excused) . " not in this package\n";
