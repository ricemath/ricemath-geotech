package com.ricemath.geotech;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** The loader of the C library and the generic call. No formula is here. */
@SuppressWarnings("restricted")
final class Native {
    static final MemoryLayout DETAIL = MemoryLayout.structLayout(
        ValueLayout.JAVA_INT, MemoryLayout.sequenceLayout(32, ValueLayout.JAVA_BYTE),
        MemoryLayout.sequenceLayout(48, ValueLayout.JAVA_BYTE), ValueLayout.JAVA_INT,
        ValueLayout.JAVA_INT, ValueLayout.JAVA_INT);
    private static final String LIB = System.mapLibraryName("ricemath_geotech_capi");
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = load();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() { }

    /** The name of the platform of this process, for example {@code linux-x86_64}. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String o = os.startsWith("win") ? "windows" : os.startsWith("mac") || os.startsWith("darwin") ? "macos"
            : os.startsWith("linux") ? "linux" : os.replace(' ', '_');
        String a = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch;
        return o + "-" + a;
    }

    private static SymbolLookup load() {
        String given = System.getProperty("ricemath.geotech.lib");
        if (given != null) {
            return SymbolLookup.libraryLookup(Path.of(given), Arena.global());
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + LIB;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                return fromJar(in);
            }
        } catch (IOException e) {
            throw new IllegalStateException("the C library of ricemath-geotech cannot be read from the jar for "
                + platform, e);
        }
        List<Path> tried = new ArrayList<>();
        Path dir = Path.of("").toAbsolutePath();
        for (Path p = dir; p != null; p = p.getParent()) {
            tried.add(p.resolve("target").resolve("release").resolve(LIB));
            tried.add(p.resolve("target").resolve("debug").resolve(LIB));
        }
        for (Path p : tried) {
            if (Files.isRegularFile(p)) {
                return SymbolLookup.libraryLookup(p, Arena.global());
            }
        }
        throw new IllegalStateException("the jar of ricemath-geotech holds no C library for the platform "
            + platform + " (" + resource.substring(1) + "); set the property ricemath.geotech.lib to the path of "
            + "the library file, or build it with cargo. Looked in: " + tried);
    }

    /** Write the library of the jar to a private temporary folder, load it and remove it at the end. */
    private static SymbolLookup fromJar(InputStream in) throws IOException {
        Path dir = Files.createTempDirectory("ricemath-geotech-");
        Path file = dir.resolve(LIB);
        Files.copy(in, file);
        SymbolLookup lookup = SymbolLookup.libraryLookup(file, Arena.global());
        if (!removeAll(file, dir)) {
            Runtime.getRuntime().addShutdownHook(new Thread(() -> removeAll(file, dir)));
        }
        return lookup;
    }

    private static boolean removeAll(Path file, Path dir) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(dir);
            return true;
        } catch (IOException e) {
            return false;
        }
    }

    static String text(MemorySegment s, long offset, long max) {
        long n = 0;
        while (n < max && s.get(ValueLayout.JAVA_BYTE, offset + n) != 0) {
            n++;
        }
        return new String(s.asSlice(offset, n).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
    }

    static void sameLength(String names, int... lengths) {
        for (int n : lengths) {
            if (n != lengths[0]) {
                throw new GeotechException("Length", names, "the arrays have different lengths", 0, -1);
            }
        }
    }

    static double[] flatten(double[][] m, int n) {
        if (m == null) {
            return null;
        }
        if (m.length != n) {
            throw new GeotechException("BadCorrelation", "correlation", "the matrix is not square", 0, -1);
        }
        double[] out = new double[n * n];
        for (int i = 0; i < n; i++) {
            if (m[i].length != n) {
                throw new GeotechException("BadCorrelation", "correlation", "the matrix is not square", 0, -1);
            }
            System.arraycopy(m[i], 0, out, i * n, n);
        }
        return out;
    }

    private static MethodHandle handle(String symbol, FunctionDescriptor fd) {
        return HANDLES.computeIfAbsent(symbol + fd, k -> LINKER.downcallHandle(
            LOOKUP.find("rm_geotech_" + symbol).orElseThrow(
                () -> new IllegalStateException("symbol not found: " + symbol)), fd));
    }

    /** Make the error of a status. The detail is the memory of a detail struct. */
    static GeotechException error(int status, MemorySegment d, long badIndex) {
        return new GeotechException(Kinds.name(status), text(d, 4, 32), text(d, 36, 48),
            d.get(ValueLayout.JAVA_INT, 84), badIndex);
    }

    /**
     * Call {@code rm_geotech_<symbol>}. The arguments are given in the order of the C function without the
     * detail. A String gives a pointer and a length. Output arguments are {@link Out} objects.
     *
     * @return the values of the outputs, in order
     */
    static Object[] call(String symbol, Object... args) {
        return run(symbol, true, args);
    }

    /** Like {@link #call} but a status is not an error: the first value of the result is the status. */
    static Object[] status(String symbol, Object... args) {
        return run(symbol, false, args);
    }

    /** Call a function with no argument that gives a size. */
    static long size(String symbol) {
        try {
            return (long) LINKER.downcallHandle(LOOKUP.find("rm_geotech_" + symbol).orElseThrow(),
                FunctionDescriptor.of(ValueLayout.JAVA_LONG)).invokeExact();
        } catch (Throwable e) {
            throw new IllegalStateException("call of " + symbol + " failed", e);
        }
    }

    private static Object[] run(String symbol, boolean throwing, Object[] args) {
        try (Arena arena = Arena.ofConfined()) {
            List<MemoryLayout> types = new ArrayList<>();
            List<Object> values = new ArrayList<>();
            List<MemorySegment> outs = new ArrayList<>();
            for (Object a : args) {
                pass(a, arena, types, values, outs);
            }
            MemorySegment detail = arena.allocate(DETAIL);
            types.add(ValueLayout.ADDRESS);
            values.add(detail);
            MemoryLayout[] t = types.toArray(new MemoryLayout[0]);
            FunctionDescriptor fd = FunctionDescriptor.of(ValueLayout.JAVA_INT, t);
            int status;
            try {
                status = (int) handle(symbol, fd).invokeWithArguments(values);
            } catch (Throwable e) {
                throw new IllegalStateException("call of " + symbol + " failed", e);
            }
            return finish(status, throwing, args, outs, detail);
        }
    }

    private static Object[] finish(int status, boolean throwing, Object[] args, List<MemorySegment> outs, MemorySegment detail) {
        List<Object> result = new ArrayList<>();
        long bad = -1;
        int k = 0;
        for (Object a : args) {
            if (a instanceof Out o) {
                MemorySegment s = outs.get(k++);
                if (o.badIndex) {
                    bad = status == 0 ? -1 : s.get(ValueLayout.JAVA_LONG, 0);
                } else if (status == 0 || !throwing) {
                    result.add(read(o, s));
                }
            }
        }
        if (!throwing) {
            result.add(0, status);
        } else if (status != 0) {
            throw error(status, detail, bad);
        }
        return result.toArray();
    }

    private static Object read(Out o, MemorySegment s) {
        if (o.reader == null) {
            return s.toArray(ValueLayout.JAVA_DOUBLE);
        }
        if (o.maker == null) {
            return o.reader.apply(s);
        }
        Object[] arr = (Object[]) o.maker.apply((int) o.count);
        for (int i = 0; i < arr.length; i++) {
            arr[i] = o.reader.apply(s.asSlice(i * o.layout.byteSize(), o.layout.byteSize()));
        }
        return arr;
    }

    private static void pass(Object a, Arena arena, List<MemoryLayout> types, List<Object> values,
                             List<MemorySegment> outs) {
        if (a instanceof Double d) {
            types.add(ValueLayout.JAVA_DOUBLE);
            values.add(d);
        } else if (a instanceof Integer i) {
            types.add(ValueLayout.JAVA_INT);
            values.add(i);
        } else if (a instanceof Boolean b) {
            types.add(ValueLayout.JAVA_INT);
            values.add(b ? 1 : 0);
        } else if (a instanceof Long l) {
            types.add(ValueLayout.JAVA_LONG);
            values.add(l);
        } else if (a instanceof String s) {
            byte[] b = s.getBytes(StandardCharsets.UTF_8);
            types.add(ValueLayout.ADDRESS);
            values.add(arena.allocateFrom(ValueLayout.JAVA_BYTE, b));
            types.add(ValueLayout.JAVA_LONG);
            values.add((long) b.length);
        } else if (a == null) {
            types.add(ValueLayout.ADDRESS);
            values.add(MemorySegment.NULL);
        } else if (a instanceof double[] d) {
            types.add(ValueLayout.ADDRESS);
            values.add(arena.allocateFrom(ValueLayout.JAVA_DOUBLE, d));
        } else if (a instanceof Settings s) {
            types.add(ValueLayout.ADDRESS);
            values.add(s.segment());
        } else if (a instanceof Measured m) {
            MemorySegment seg = arena.allocate(Measured.LAYOUT);
            m.write(seg);
            types.add(Measured.LAYOUT);
            values.add(seg);
        } else if (a instanceof CStruct[] arr) {
            MemoryLayout l = arr.length == 0 ? ValueLayout.JAVA_DOUBLE : arr[0].layout();
            MemorySegment seg = arena.allocate(l.byteSize() * Math.max(arr.length, 1), 8);
            for (int i = 0; i < arr.length; i++) {
                arr[i].write(seg.asSlice(i * l.byteSize(), l.byteSize()));
            }
            types.add(ValueLayout.ADDRESS);
            values.add(seg);
        } else if (a instanceof Out o) {
            MemorySegment seg = arena.allocate(o.layout.byteSize() * o.count, 8);
            outs.add(seg);
            types.add(ValueLayout.ADDRESS);
            values.add(seg);
        } else {
            throw new IllegalArgumentException("argument type " + a.getClass());
        }
    }
}
