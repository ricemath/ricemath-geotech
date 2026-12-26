import com.ricemath.geotech.Geotech;
import java.lang.reflect.Method;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Helpers of the tests. */
final class Check {
    private Check() { }

    static Path root() {
        Path p = Path.of(System.getProperty("repo.root", ".")).toAbsolutePath();
        return p;
    }

    static void ok(boolean cond, String message) {
        if (!cond) {
            throw new AssertionError(message);
        }
    }

    static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder sb = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            sb.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return sb.toString();
    }

    static List<Method> methods(String name) {
        List<Method> out = new ArrayList<>();
        for (Method m : Geotech.class.getMethods()) {
            if (m.getName().equals(name) && java.lang.reflect.Modifier.isStatic(m.getModifiers())) {
                out.add(m);
            }
        }
        return out;
    }
}
