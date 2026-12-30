<?php

declare(strict_types=1);

use RiceMath\Geotech\ErrorKind;
use RiceMath\Geotech\GeotechException;
use RiceMath\Geotech\Native;

require __DIR__ . '/bootstrap.php';

// Run in a child process: the loader keeps the first library it loads.
$lib = getenv('RICEMATH_GEOTECH_LIB');
check($lib !== false && is_file($lib), 'RICEMATH_GEOTECH_LIB must name the built library');

if (($argv[1] ?? '') === 'child') {
    try {
        Native::ffi();
    } catch (GeotechException $e) {
        check($e->kind === ErrorKind::LibraryNotFound, 'kind is ' . $e->kind->name);
        echo $e->reason;
        exit(0);
    }
    echo 'LOADED';
    exit(0);
}

$run = static function (array $env) use ($argv): string {
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($argv[0]) . ' child';

    return (string) shell_exec('env -i ' . implode(' ', array_map(
        static fn(string $k, string $v): string => $k . '=' . escapeshellarg($v),
        array_keys($env),
        $env,
    )) . ' RICEMATH_GEOTECH_LIB_UNUSED=1 ' . $cmd . ' 2>&1');
};

check($run(['RICEMATH_GEOTECH_LIB' => $lib]) === 'LOADED', 'the library of RICEMATH_GEOTECH_LIB does not load');
$none = $run(['RICEMATH_GEOTECH_LIB' => '/nonexistent/libricemath_geotech_capi.so']);
check(str_contains($none, 'RICEMATH_GEOTECH_LIB') && str_contains($none, 'php/lib')
    && str_contains($none, 'system search'), "the error does not name each place: $none");
echo "php loader: ok\n";
