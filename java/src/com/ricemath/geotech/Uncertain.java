package com.ricemath.geotech;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * An uncertain result.
 *
 * @param value the value
 * @param stdDev the standard deviation
 * @param warning a warning, or null
 */
public record Uncertain(double value, double stdDev, Warning warning) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT,
        MemoryLayout.sequenceLayout(32, ValueLayout.JAVA_BYTE), MemoryLayout.paddingLayout(4));

    static Uncertain read(MemorySegment s) {
        int kind = s.get(ValueLayout.JAVA_INT, 16);
        Warning w = kind == 0 ? null
            : new Warning(kind == 1 ? "NearLimit" : "OutsideCalibration", Native.text(s, 20, 32));
        return new Uncertain(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8), w);
    }
}
