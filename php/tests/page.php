<?php
declare(strict_types=1);

require __DIR__ . '/common.php';

// Takes the example and its output from php/README.md, runs the example and compares.
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(preg_match('/```php\n(.*?)```\s+Output:\s+```text\n(.*?)```/s', $page, $m) === 1, 'no example with output on the page');
[, $code, $want] = $m;
$code = str_replace("require 'vendor/autoload.php';", "require '" . dirname(__DIR__) . "/src/autoload.php';", $code);
$dir = repo_root() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = $dir . '/page_example.php';
file_put_contents($file, $code);
$got = (string) shell_exec(escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1');
check(trim($got) === trim($want), "example output differs\n--- got\n$got--- want\n$want");
echo "page ok: the example ran and its output matches\n";
