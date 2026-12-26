package com.ricemath.geotech;

import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;

/** A record that has the memory form of a C struct. */
public interface CStruct {
    /**
     * The layout of the C struct.
     *
     * @return the layout
     */
    MemoryLayout layout();

    /**
     * Write the fields into memory.
     *
     * @param s the memory of the struct
     */
    void write(MemorySegment s);
}
