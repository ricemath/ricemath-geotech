package com.ricemath.geotech;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.util.function.Function;
import java.util.function.IntFunction;

/** An output argument of a C call. Used by the generated code. */
final class Out {
    final MemoryLayout layout;
    final long count;
    final Function<MemorySegment, ?> reader;
    final IntFunction<?> maker;
    final boolean badIndex;

    private Out(MemoryLayout layout, long count, Function<MemorySegment, ?> reader, IntFunction<?> maker,
                boolean badIndex) {
        this.layout = layout;
        this.count = count;
        this.reader = reader;
        this.maker = maker;
        this.badIndex = badIndex;
    }

    static Out dbl() {
        return new Out(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 1,
            s -> s.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0), null, false);
    }

    static Out doubles(long n) {
        return new Out(java.lang.foreign.ValueLayout.JAVA_DOUBLE, Math.max(n, 1), null, null, false);
    }

    static Out struct(MemoryLayout layout, Function<MemorySegment, ?> reader) {
        return new Out(layout, 1, reader, null, false);
    }

    static Out structs(MemoryLayout layout, Function<MemorySegment, ?> reader, long n, IntFunction<?> maker) {
        return new Out(layout, Math.max(n, 1), reader, maker, false);
    }

    static Out index() {
        return new Out(java.lang.foreign.ValueLayout.JAVA_LONG, 1, null, null, true);
    }

    static Out size() {
        return new Out(java.lang.foreign.ValueLayout.JAVA_LONG, 1,
            s -> s.get(java.lang.foreign.ValueLayout.JAVA_LONG, 0), null, false);
    }

    static Out flag() {
        return new Out(java.lang.foreign.ValueLayout.JAVA_INT, 1,
            s -> s.get(java.lang.foreign.ValueLayout.JAVA_INT, 0), null, false);
    }

    static Out cstring(long n) {
        return new Out(java.lang.foreign.ValueLayout.JAVA_BYTE, Math.max(n, 1), s -> Native.text(s, 0, s.byteSize()),
            null, false);
    }
}
