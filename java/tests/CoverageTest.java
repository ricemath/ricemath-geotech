import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Reads the C header: each function has a Java method, and each uncertain form too. */
public final class CoverageTest {
    private CoverageTest() { }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when the header cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Check.root().resolve("capi").resolve("include").resolve("ricemath_geotech.h"));
        Matcher m = Pattern.compile("int32_t rm_geotech_(\\w+)\\(").matcher(header);
        List<String> missing = new ArrayList<>();
        int found = 0;
        int uncertain = 0;
        while (m.find()) {
            String c = m.group(1);
            if (c.startsWith("settings_")) {
                continue;
            }
            found++;
            if (c.endsWith("_u") || c.endsWith("_propagate")) {
                uncertain++;
            }
            String stem = c.endsWith("_with") ? c.substring(0, c.length() - 5) : c;
            String name = Check.camel(stem.replaceAll("_(u|propagate|batch)$", "")) + suffix(stem);
            if (Check.methods(name).isEmpty()) {
                missing.add(c + " -> " + name);
            }
        }
        Check.ok(found > 0, "no function found in the header");
        Check.ok(uncertain > 0, "no uncertain form found in the header");
        Check.ok(missing.isEmpty(), "no Java method for: " + missing);
        System.out.println("java coverage: " + found + " functions of the header, " + uncertain + " uncertain forms");
    }

    private static String suffix(String stem) {
        if (stem.endsWith("_u")) {
            return "U";
        }
        return stem.endsWith("_propagate") ? "Propagate" : stem.endsWith("_batch") ? "Batch" : "";
    }
}
