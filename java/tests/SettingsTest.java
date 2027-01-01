import com.ricemath.geotech.GeotechException;
import com.ricemath.geotech.Geotech;
import com.ricemath.geotech.Measured;
import com.ricemath.geotech.Settings;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** Replays spec/config_cases.tsv and tests the calls to read, set, default, write and describe settings. */
public final class SettingsTest {
    private SettingsTest() { }

    private static String unescape(String s) {
        return s.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t");
    }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        int cases = 0;
        for (String line : Files.readAllLines(Check.root().resolve("spec").resolve("config_cases.tsv"))) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t", -1);
            Settings s = Settings.defaults();
            String[] words = c[3].split(" ");
            try {
                int n = c[1].equals("yaml") ? s.applyYaml(unescape(c[2])) : s.applyEnvText(unescape(c[2]));
                Check.ok(words[0].equals("ok") && n == Integer.parseInt(words[1]), c[0] + " count " + n);
            } catch (GeotechException e) {
                Check.ok(words[0].equals("error") && e.kind().equals(words[1]), c[0] + " " + e.kind());
            }
            if (c.length > 4) {
                for (String check : c[4].split(";")) {
                    if (check.isEmpty()) {
                        continue;
                    }
                    String[] kv = check.split("=");
                    String[] vs = kv[1].split(" ");
                    Measured m = s.get(kv[0]);
                    Check.ok(m.value() == Double.parseDouble(vs[0]) && m.stdDev() == Double.parseDouble(vs[1]), c[0] + " " + kv[0]);
                }
            }
            cases++;
        }
        Check.ok(cases >= 41, "only " + cases + " config cases");
        fractions();
        other();
        System.out.println("java settings: " + cases + " config cases");
    }

    // Given generated exact fractions, when setFraction runs, then values replay bit for bit.
    private static void fractions() throws Exception {
        Settings s = Settings.defaults();
        for (String line : Files.readAllLines(Check.root().resolve("tests/fixtures/exact_numbers.tsv"))) {
            String[] c = line.split("\\t");
            if (c[0].equals("id") || c[1].equals("-")) {
                continue;
            }
            long num = Long.parseLong(c[1]);
            long den = Long.parseLong(c[2]);
            if (num < 0) {
                continue; // This setting requires a positive value.
            }
            s.set("unit_weight_water", s.get("unit_weight_water").value(), 1.0);
            Check.ok(s.setFraction("unit_weight_water", num, den) == s, "fraction chaining");
            Measured value = s.get("unit_weight_water");
            Check.ok(Double.doubleToRawLongBits(value.value()) == Long.parseUnsignedLong(c[3], 16), c[0]);
            Check.ok(value.stdDev() == 0.0, "fraction clears standard deviation");
        }
        long before = s.fingerprint();
        for (String key : new String[] {"no.such.key", "local_shear_fraction"}) {
            try {
                s.setFraction(key, 2, 1);
                Check.ok(false, "invalid key or setting range accepted");
            } catch (GeotechException e) {
                Check.ok(e.kind().equals(key.equals("no.such.key") ? "UnknownKey" : "OutOfRange"), e.kind());
            }
            Check.ok(s.fingerprint() == before, "failed fraction changes nothing");
        }
        long[][] invalid = {{1, 0}, {1, -1}, {Long.MAX_VALUE, 1}, {1, Long.MAX_VALUE}};
        for (long[] fraction : invalid) {
            try {
                s.setFraction("unit_weight_water", fraction[0], fraction[1]);
                Check.ok(false, "invalid fraction accepted");
            } catch (GeotechException e) {
                Check.ok(e.kind().equals("BadNumber"), e.kind());
            }
            Check.ok(s.fingerprint() == before, "failed fraction changes nothing");
        }
    }

    private static void other() throws Exception {
        Settings s = Settings.defaults();
        String text = s.yaml();
        Check.ok(text.contains("geotech"), "yaml text");
        Settings back = Settings.fromYaml(text);
        Check.ok(back.fingerprint() == s.fingerprint(), "yaml round trip");
        Path file = Files.createTempFile("geotech", ".yml");
        try {
            Files.writeString(file, "geotech:\n  constants.gravitational_constant: 6.7e-11\n");
            Check.ok(Settings.fromFile(file).get("constants.gravitational_constant").value() == 6.7e-11, "file");
        } finally {
            Files.delete(file);
        }
        Settings env = Settings.fromEnvironment(Map.of("RICEMATH_GEOTECH_UNIT_WEIGHT_WATER", "9810", "OTHER", "1"));
        Check.ok(env.get("unit_weight_water").value() == 9810.0, "environment");
        Check.ok(env.fingerprint() != s.fingerprint(), "fingerprint changes");
        Settings.setDefault(env);
        double changed = Geotech.unitWeightDry(2.65, 0.6);
        Settings.setDefault(Settings.defaults());
        double plain = Geotech.unitWeightDry(2.65, 0.6);
        Check.ok(changed != plain, "the default settings are used");
        Check.ok(Geotech.unitWeightDry(Settings.defaults(), 2.65, 0.6) == plain, "settings argument");
        Check.ok(!Settings.describe().isEmpty(), "describe");
        s.set("constants.gravitational_constant", 6.7e-11, 1e-13);
        Check.ok(s.get("constants.gravitational_constant").stdDev() == 1e-13, "set");
        try {
            s.set("no.such.key", 1.0);
            Check.ok(false, "unknown key gave no error");
        } catch (GeotechException e) {
            Check.ok(e.kind().equals("UnknownKey"), e.kind());
        }
    }
}
