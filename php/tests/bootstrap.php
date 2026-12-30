<?php

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $msg in $file:$line\n");
    exit(1);
});
require dirname(__DIR__) . '/src/autoload.php';

/** Fail the test with a message. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Return the root folder of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Return the function names of the C header. */
function headerNames(): array
{
    $text = (string) file_get_contents(repoRoot() . '/capi/include/ricemath_geotech.h');
    preg_match_all('/^\w[\w ]*? \*?rm_geotech_(\w+)\(/m', $text, $m);

    return $m[1];
}
