<?php

declare(strict_types=1);

namespace RiceMath\Geotech;

/** The one exception of the package. It has the fields of the error detail of the C library. */
final class GeotechException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument = '',
        public readonly string $reason = '',
        public readonly int $textLine = 0,
        public readonly int $start = 0,
        public readonly int $end = 0,
        public readonly ?int $badIndex = null,
    ) {
        $text = $kind->name;
        if ($argument !== '') {
            $text .= ": argument $argument";
        }
        if ($reason !== '') {
            $text .= ": $reason";
        }
        parent::__construct($text, $kind->value);
    }
}
