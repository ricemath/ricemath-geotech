import com.ricemath.geotech.Geotech;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays tests/data/*.tsv (the reference data of the other languages) through the Java package. */
public final class ReplayTest {
    private ReplayTest() { }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when a file cannot be read or a call fails
     */
    public static void main(String[] args) throws Exception {
        int compared = 0;
        Path dir = Check.root().resolve("tests").resolve("data");
        List<Path> files;
        try (var s = Files.list(dir)) {
            files = s.filter(p -> p.toString().endsWith(".tsv")).sorted().toList();
        }
        for (Path file : files) {
            for (String line : Files.readAllLines(file)) {
                String[] f = line.split("\t");
                if (f.length < 3 || f[0].equals("name")) {
                    continue;
                }
                double want;
                double[] in;
                try {
                    want = Double.parseDouble(f[2]);
                    String[] parts = f[1].split(";");
                    in = new double[parts.length];
                    for (int i = 0; i < in.length; i++) {
                        in[i] = Double.parseDouble(parts[i]);
                    }
                } catch (NumberFormatException e) {
                    continue;
                }
                Method m = find(Check.camel(f[0]), in.length);
                if (m == null || Double.isNaN(want)) {
                    continue;
                }
                Object[] boxed = new Object[in.length];
                for (int i = 0; i < in.length; i++) {
                    boxed[i] = in[i];
                }
                double got = (Double) m.invoke(null, boxed);
                double tol = 1e-9 * Math.max(Math.abs(want), 1e-300);
                Check.ok(got == want || Math.abs(got - want) <= tol, file + " " + f[0] + " " + f[1] + ": " + got + " vs " + want);
                compared++;
            }
        }
        Check.ok(compared >= 50, "only " + compared + " reference rows compared");
        System.out.println("java replay: " + compared + " reference rows");
    }

    private static Method find(String name, int count) {
        for (Method m : Check.methods(name)) {
            boolean allDouble = m.getReturnType() == double.class && m.getParameterCount() == count;
            for (Class<?> c : m.getParameterTypes()) {
                allDouble &= c == double.class;
            }
            if (allDouble) {
                return m;
            }
        }
        return null;
    }
}
