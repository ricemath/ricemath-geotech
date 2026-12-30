<?php

declare(strict_types=1);

use RiceMath\Geotech\ErrorKind;
use RiceMath\Geotech\Geotech;
use RiceMath\Geotech\GeotechException;
use RiceMath\Geotech\Measured;

require __DIR__ . '/bootstrap.php';

function expectError(callable $call, ErrorKind $kind, string $what): GeotechException
{
    try {
        $call();
    } catch (GeotechException $e) {
        check($e->kind === $kind, "$what: kind {$e->kind->name}, want {$kind->name}");

        return $e;
    }
    check(false, "$what: no exception");
    throw new LogicException('unreachable');
}

$e = expectError(static fn() => Geotech::voidRatioFromPorosity(1.5), ErrorKind::OutOfRange, 'porosity 1.5');
check($e->argument === 'porosity', "argument is {$e->argument}");
check(is_string($e->reason), 'reason is not a text');
expectError(static fn() => Geotech::voidRatioFromPorosity(NAN), ErrorKind::OutOfRange, 'NaN');
$e = expectError(
    static fn() => Geotech::voidRatioFromPorosityBatch([0.2, 0.3, 1.4]),
    ErrorKind::OutOfRange,
    'batch',
);
check($e->badIndex === 2, 'badIndex is ' . var_export($e->badIndex, true));
expectError(static fn() => Geotech::darcyVelocityBatch([1.0], [1.0, 2.0]), ErrorKind::Length, 'columns');
expectError(
    static fn() => Geotech::voidRatioFromPorosityPropagate([0.4], [-0.1]),
    ErrorKind::BadStdDev,
    'negative standard deviation',
);
expectError(
    static fn() => Geotech::voidRatioFromPorosityPropagate([0.4], [0.1], [[1.0, 0.0]]),
    ErrorKind::BadCorrelation,
    'correlation shape',
);
expectError(static fn() => Geotech::voidRatioFromPorosityPropagate([0.4, 0.5], [0.1]), ErrorKind::Length, 'count');
expectError(
    static fn() => Geotech::darcyVelocityU(new Measured(1.0, -1.0), new Measured(1.0)),
    ErrorKind::BadStdDev,
    'negative stdDev in U',
);
echo "php errors: ok\n";
