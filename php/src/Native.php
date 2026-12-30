<?php

declare(strict_types=1);

namespace RiceMath\Geotech;

use FFI;
use FFI\CData;

/** The loader of the C library and the helpers that move numbers to and from C memory. */
final class Native
{
    private static ?FFI $ffi = null;

    private function __construct()
    {
    }

    /** The library file name of this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_geotech_capi.dll',
            'Darwin' => 'libricemath_geotech_capi.dylib',
            default => 'libricemath_geotech_capi.so',
        };
    }

    /** Return the FFI object. The order is RICEMATH_GEOTECH_LIB, then php/lib/, then the system search. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        $env = getenv('RICEMATH_GEOTECH_LIB');
        $candidates = [];
        if ($env !== false && $env !== '') {
            $candidates['RICEMATH_GEOTECH_LIB'] = $env;
        }
        $candidates['php/lib'] = dirname(__DIR__) . '/lib/' . self::fileName();
        $candidates['system search'] = self::fileName();
        foreach ($candidates as $label => $path) {
            if ($label !== 'system search' && !is_file($path)) {
                $tried[] = "$label ($path): no such file";
                continue;
            }
            try {
                self::$ffi = FFI::cdef($declarations, $path);

                return self::$ffi;
            } catch (FFI\Exception $e) {
                $tried[] = "$label ($path): " . $e->getMessage();
            }
        }
        throw new GeotechException(ErrorKind::LibraryNotFound, 'library', 'tried: ' . implode('; ', $tried));
    }

    /** A new error detail. */
    public static function detail(): CData
    {
        return self::ffi()->new('rm_geotech_detail[1]');
    }

    /** Read a text of a C struct up to its final zero byte. */
    public static function text(CData $chars): string
    {
        $raw = FFI::string($chars, FFI::sizeof($chars));

        return explode("\0", $raw)[0];
    }

    /** Throw the exception of a status that is not 0. */
    public static function check(int $status, CData $detail, ?int $badIndex = null): void
    {
        if ($status === 0) {
            return;
        }
        throw new GeotechException(
            ErrorKind::tryFrom($status) ?? ErrorKind::Unknown,
            self::text($detail[0]->argument),
            self::text($detail[0]->reason),
            (int) $detail[0]->line,
            (int) $detail[0]->start,
            (int) $detail[0]->end,
            $badIndex,
        );
    }

    /** @param array<mixed> $values */
    public static function doubles(array $values, ?int $expect = null): CData
    {
        $n = count($values);
        if ($expect !== null && $n !== $expect) {
            throw new GeotechException(ErrorKind::Length, 'values', "expected $expect numbers, got $n");
        }
        $c = self::ffi()->new('double[' . max($n, 1) . ']');
        $i = 0;
        foreach ($values as $v) {
            if (!is_int($v) && !is_float($v)) {
                throw new GeotechException(ErrorKind::NotFinite, "element $i", 'not a number');
            }
            $c[$i++] = (float) $v;
        }

        return $c;
    }

    /** @param array<mixed> $rows */
    public static function matrix(array $rows, int $n): CData
    {
        if (count($rows) !== $n) {
            throw new GeotechException(ErrorKind::BadCorrelation, 'correlation', "expected $n rows");
        }
        $flat = [];
        foreach ($rows as $row) {
            if (!is_array($row) || count($row) !== $n) {
                throw new GeotechException(ErrorKind::BadCorrelation, 'correlation', "each row needs $n numbers");
            }
            array_push($flat, ...array_values($row));
        }

        return self::doubles($flat, $n * $n);
    }

    /**
     * @param array<array<mixed>> $columns
     */
    public static function sameLength(array $columns): int
    {
        $len = count($columns[0]);
        foreach ($columns as $column) {
            if (count($column) !== $len) {
                throw new GeotechException(ErrorKind::Length, 'columns', 'the columns have different lengths');
            }
        }

        return $len;
    }

    /** @return list<float> */
    public static function list(CData $c, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $c[$i];
        }

        return $out;
    }

    /** A C measured number. */
    public static function measured(Measured $m): CData
    {
        $c = self::ffi()->new('rm_geotech_measured');
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;

        return $c;
    }
}
