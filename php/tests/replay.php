<?php

declare(strict_types=1);

use RiceMath\Geotech\Geotech;

require __DIR__ . '/bootstrap.php';

// The data of the Java replay test: tests/data/*.tsv, the same tolerance (relative 1e-9).
// The C library has no float form, so each row is replayed in double.
$compared = 0;
$noData = [];
$seen = [];
foreach (glob(repoRoot() . '/tests/data/*.tsv') ?: [] as $file) {
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        $f = explode("\t", $line);
        if (count($f) < 3 || $f[0] === 'name' || !is_numeric($f[2])) {
            continue;
        }
        $in = array_map(static fn(string $s): float|null => is_numeric($s) ? (float) $s : null, explode(';', $f[1]));
        $method = lcfirst(str_replace('_', '', ucwords($f[0], '_')));
        if (in_array(null, $in, true) || !method_exists(Geotech::class, $method)) {
            continue;
        }
        $ref = new ReflectionMethod(Geotech::class, $method);
        if ((string) $ref->getReturnType() !== 'float' || $ref->getNumberOfParameters() !== count($in)) {
            continue;
        }
        $want = (float) $f[2];
        if (is_nan($want)) {
            continue;
        }
        $got = Geotech::$method(...$in);
        $tol = 1e-9 * max(abs($want), 1e-300);
        check($got === $want || abs($got - $want) <= $tol, "$file $f[0] $f[1]: $got vs $want");
        $compared++;
        $seen[$method] = true;
    }
}
check($compared >= 50, "only $compared reference rows compared");
foreach ((new ReflectionClass(Geotech::class))->getMethods(ReflectionMethod::IS_STATIC) as $m) {
    if (!isset($seen[$m->getName()]) && !str_ends_with($m->getName(), 'U')
        && !str_ends_with($m->getName(), 'Batch') && !str_ends_with($m->getName(), 'Propagate')) {
        $noData[] = $m->getName();
    }
}
echo "php replay: $compared reference rows\n";
echo 'php replay: no replay data for ' . count($noData) . " functions (the data has other forms or no row): "
    . implode(', ', $noData) . "\n";
