import com.ricemath.geotech.Geotech;
import com.ricemath.geotech.GeotechException;
import com.ricemath.geotech.Measured;
import com.ricemath.geotech.Settings;
import java.lang.reflect.Array;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.util.ArrayList;
import java.util.List;

/** Each function gives a GeotechException for an invalid input (every number is NaN). */
public final class ErrorsTest {
    private ErrorsTest() { }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when a call fails in a way that is not a GeotechException
     */
    public static void main(String[] args) throws Exception {
        int count = 0;
        List<String> bad = new ArrayList<>();
        for (Method m : Geotech.class.getMethods()) {
            if (!java.lang.reflect.Modifier.isStatic(m.getModifiers())) {
                continue;
            }
            Object[] a = new Object[m.getParameterCount()];
            for (int i = 0; i < a.length; i++) {
                a[i] = invalid(m.getParameterTypes()[i], m.getName());
            }
            try {
                m.invoke(null, a);
                bad.add(m.getName() + " gave no error");
            } catch (java.lang.reflect.InvocationTargetException e) {
                if (!(e.getCause() instanceof GeotechException)) {
                    throw e;
                }
            }
            count++;
        }
        Check.ok(bad.isEmpty(), bad.toString());
        Check.ok(count > 50, "only " + count + " methods tried");
        GeotechException e = null;
        try {
            Geotech.voidRatioFromPorosity(2.0);
        } catch (GeotechException x) {
            e = x;
        }
        Check.ok(e != null && e.kind().equals("OutOfRange") && e.argument().equals("porosity"), "error fields");
        try {
            Geotech.voidRatioFromPorosityBatch(new double[] {0.3, 2.0, 0.4});
            Check.ok(false, "batch gave no error");
        } catch (GeotechException x) {
            Check.ok(x.badIndex() == 1, "bad index " + x.badIndex());
        }
        System.out.println("java errors: " + count + " methods give an error for an invalid input");
    }

    private static Object invalid(Class<?> t, String method) throws Exception {
        if (t == double.class) {
            return Double.NaN;
        }
        if (t == int.class) {
            return 0;
        }
        if (t == boolean.class) {
            return false;
        }
        if (t == String.class) {
            return "";
        }
        if (t == Settings.class) {
            return Settings.getDefault();
        }
        if (t == Measured.class) {
            return new Measured(Double.NaN, 0.0);
        }
        if (t == double[].class) {
            return new double[] {Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN, Double.NaN}.length == 0
                ? null : filled(method);
        }
        if (t == double[][].class) {
            return null;
        }
        Class<?> element = t.getComponentType();
        Object arr = Array.newInstance(element, 1);
        RecordComponent[] rc = element.getRecordComponents();
        Object[] fields = new Object[rc.length];
        for (int i = 0; i < rc.length; i++) {
            fields[i] = rc[i].getType() == double.class ? (Object) Double.NaN : (Object) 0;
        }
        Array.set(arr, 0, element.getDeclaredConstructors()[0].newInstance(fields));
        return arr;
    }

    private static double[] filled(String method) {
        int n = 1;
        if (method.endsWith("Propagate")) {
            for (Method u : Check.methods(method.replace("Propagate", "U"))) {
                n = 0;
                for (Class<?> c : u.getParameterTypes()) {
                    n += c == Measured.class ? 1 : 0;
                }
            }
        }
        double[] d = new double[n];
        java.util.Arrays.fill(d, Double.NaN);
        return d;
    }
}
