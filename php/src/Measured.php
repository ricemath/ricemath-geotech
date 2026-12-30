<?php

declare(strict_types=1);

namespace RiceMath\Geotech;

/** A measured number: a value and a standard deviation. A standard deviation of 0 is an exact number. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}
