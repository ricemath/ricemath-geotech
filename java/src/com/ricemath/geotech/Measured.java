package com.ricemath.geotech;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * A measured number: a value and a standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation, 0 for an exact number
 */
public record Measured(double value, double stdDev) implements CStruct {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);

    /**
     * An exact number.
     *
     * @param value the value
     */
    public Measured(double value) {
        this(value, 0.0);
    }

    @Override
    public MemoryLayout layout() {
        return LAYOUT;
    }

    @Override
    public void write(MemorySegment s) {
        s.set(ValueLayout.JAVA_DOUBLE, 0, value);
        s.set(ValueLayout.JAVA_DOUBLE, 8, stdDev);
    }

    static Measured read(MemorySegment s) {
        return new Measured(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8));
    }
}
