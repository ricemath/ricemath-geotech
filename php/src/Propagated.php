<?php

declare(strict_types=1);

namespace RiceMath\Geotech;

/** The result of a propagate call and the derivative of the result with respect to each input. */
final readonly class Propagated
{
    /** @param list<float> $gradient */
    public function __construct(public Uncertain $result, public array $gradient)
    {
    }
}
