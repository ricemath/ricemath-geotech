<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

$names = headerNames();
check(count($names) > 0, 'no function name found in the C headers');
$source = (string) file_get_contents(dirname(__DIR__) . '/src/Geotech.php');
$skipped = [];
foreach (explode("\n", trim((string) file_get_contents(dirname(__DIR__) . '/not-in-this-package.tsv'))) as $line) {
    $cols = explode("\t", $line);
    check(count($cols) === 2 && $cols[1] !== '', "bad line in not-in-this-package.tsv: $line");
    $skipped[$cols[0]] = $cols[1];
}
$wrapped = 0;
$missing = [];
foreach ($names as $name) {
    $full = "rm_geotech_$name";
    if (str_contains($source, "->$full(")) {
        check(!isset($skipped[$full]), "$full has a wrapper and a line in not-in-this-package.tsv");
        $wrapped++;
    } elseif (!isset($skipped[$full])) {
        $missing[] = $full;
    }
}
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
foreach (array_keys($skipped) as $full) {
    check(in_array(substr($full, strlen('rm_geotech_')), $names, true), "$full is not in the C headers");
}
check($wrapped > 0, 'no wrapper found');
echo "php coverage: $wrapped functions with a call, " . count($skipped) . " in not-in-this-package.tsv\n";
