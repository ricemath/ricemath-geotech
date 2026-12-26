import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The example of java/README.md is the file java/examples/Example.java, and its output is the shown output. */
public final class ExampleTest {
    private ExampleTest() { }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when the page cannot be read
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Check.root().resolve("java").resolve("README.md"));
        Check.ok(page.contains("<!-- user-page -->"), "the mark of the user page");
        Matcher code = Pattern.compile("```java\n(.*?)```", Pattern.DOTALL).matcher(page);
        Check.ok(code.find(), "no java block in the page");
        String file = Files.readString(Path.of(Check.root().toString(), "java", "examples", "Example.java"));
        Check.ok(code.group(1).strip().equals(file.strip()), "the java block differs from java/examples/Example.java");
        Matcher shown = Pattern.compile("```text\n(.*?)```", Pattern.DOTALL).matcher(page);
        Check.ok(shown.find(), "no output block in the page");
        PrintStream old = System.out;
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        System.setOut(new PrintStream(bytes, true, StandardCharsets.UTF_8));
        try {
            Example.main(new String[0]);
        } finally {
            System.setOut(old);
        }
        Check.ok(bytes.toString(StandardCharsets.UTF_8).strip().equals(shown.group(1).strip()),
            "the output differs from the page: " + bytes);
        System.out.println("java page example: ok");
    }
}
