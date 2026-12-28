<?php
declare(strict_types=1);

// Shared helpers of the plain test programs: E_ALL, any message is a failure, exit code 1.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDOUT, "FAIL: PHP message: $text at $file:$line\n");
    exit(1);
});

require dirname(__DIR__) . '/src/autoload.php';

/** Stop with exit code 1 when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDOUT, "FAIL: $message\n");
        exit(1);
    }
}

/** The root folder of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}
