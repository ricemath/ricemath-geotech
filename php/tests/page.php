<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// Run the example of php/README.md and compare its output with the block that follows it.
$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page says the package is in preparation');
check(preg_match('/```php\n(.*?)```\n\n```text\n(.*?)```/s', $page, $m) === 1, 'no php block with a text block');
$file = tempnam(sys_get_temp_dir(), 'geotech-page-');
check($file !== false, 'no temporary file');
file_put_contents($file, $m[1]);
chdir(repoRoot());
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 ' . escapeshellarg($file) . ' 2>&1';
$got = (string) shell_exec($cmd);
unlink($file);
check($got === $m[2], "the output of the example differs:\n--- got\n$got--- page\n{$m[2]}");
foreach (['`ffi.enable`', 'preload'] as $word) {
    check(str_contains($page, trim($word, '`')), "the page does not explain $word");
}
echo "php page: the example runs and its output equals the page\n";
