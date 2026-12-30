<?php

declare(strict_types=1);

namespace RiceMath\Geotech;

use FFI\CData;

/**
 * A result with a standard deviation. `warning` is null, 'NearLimit' or 'OutsideCalibration';
 * `warningInput` is the name of the input that causes the warning.
 */
final readonly class Uncertain
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public ?string $warning,
        public string $warningInput,
    ) {
    }

    /** Read the result from C memory. */
    public static function fromC(CData $c): self
    {
        $warning = match ($c->warning_kind) {
            1 => 'NearLimit',
            2 => 'OutsideCalibration',
            default => null,
        };

        return new self((float) $c->value, (float) $c->std_dev, $warning, Native::text($c->warning_input));
    }
}
