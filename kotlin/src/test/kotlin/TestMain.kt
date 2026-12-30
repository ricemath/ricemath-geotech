import com.ricemath.geotech.kotlin.Geotech
import com.ricemath.geotech.kotlin.GeotechException
import java.io.ByteArrayOutputStream
import java.io.PrintStream
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max

/** Tests of the Kotlin package. Use: TestMainKt coverage | replay | errors | page. */
private fun root(): Path = Path.of(System.getProperty("repo.root", ".")).toAbsolutePath()

private fun check(cond: Boolean, message: () -> String) {
    if (!cond) throw AssertionError(message())
}

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun kotlinFunctionNames(): Set<String> {
    val dir = root().resolve("kotlin/src/main/kotlin")
    val names = HashSet<String>()
    Files.walk(dir).use { stream ->
        stream.filter { it.toString().endsWith(".kt") }.forEach { file ->
            Regex("""\n\s+fun (\w+)\(""").findAll(Files.readString(file)).forEach { names.add(it.groupValues[1]) }
        }
    }
    return names
}

private fun suffix(stem: String): String = when {
    stem.endsWith("_u") -> "U"
    stem.endsWith("_propagate") -> "Propagate"
    stem.endsWith("_batch") -> "Batch"
    else -> ""
}

/** Every function of the C headers has a call in the wrapper or a line in the list of reasons. */
private fun coverage() {
    val headers = Files.list(root().resolve("capi/include")).use { s ->
        s.filter { it.toString().endsWith(".h") }.toList()
    }
    val cNames = headers.flatMap { h ->
        Regex("""\brm_geotech_(\w+)\(""").findAll(Files.readString(h)).map { it.groupValues[1] }.toList()
    }.distinct()
    check(cNames.isNotEmpty()) { "no function found in the C headers" }
    val reasons = Files.readAllLines(root().resolve("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .associate { line ->
            val cells = line.split("\t")
            check(cells.size == 2 && cells[1].isNotBlank()) { "not-in-this-package.tsv: need function, tab, reason: $line" }
            cells[0] to cells[1]
        }
    val have = kotlinFunctionNames()
    val missing = ArrayList<String>()
    var wrapped = 0
    for (c in cNames) {
        val stem = if (c.endsWith("_with")) c.removeSuffix("_with") else c
        val name = camel(stem.replace(Regex("_(u|propagate|batch)$"), "")) + suffix(stem)
        when {
            name in have && !c.startsWith("settings_") -> wrapped++
            reasons.containsKey("rm_geotech_$c") || reasons.containsKey(c) -> Unit
            else -> missing.add("$c -> $name")
        }
    }
    check(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: $missing" }
    println("kotlin coverage: ${cNames.size} functions of the headers, $wrapped wrapped, ${reasons.size} with a reason")
}

private fun findDoubleMethod(name: String, count: Int): Method? =
    Geotech::class.java.methods.firstOrNull { m ->
        m.name == name && m.parameterCount == count && m.returnType == Double::class.javaPrimitiveType &&
            m.parameterTypes.all { it == Double::class.javaPrimitiveType }
    }

/** Replay the .tsv files of tests/data, the data of the Java tests, at the tolerance of the Java test. */
private fun replay() {
    val dir = root().resolve("tests/data")
    val files = Files.list(dir).use { s -> s.filter { it.toString().endsWith(".tsv") }.sorted().toList() }
    var compared = 0
    val replayed = HashSet<String>()
    for (file in files) {
        for (line in Files.readAllLines(file)) {
            val f = line.split("\t")
            if (f.size < 3 || f[0] == "name") continue
            val want = f[2].toDoubleOrNull() ?: continue
            val input = f[1].split(";").map { it.toDoubleOrNull() }
            if (input.any { it == null }) continue
            val m = findDoubleMethod(camel(f[0]), input.size)
            if (m == null || want.isNaN()) continue
            val got = m.invoke(Geotech, *input.toTypedArray()) as Double
            val tol = 1e-9 * max(abs(want), 1e-300)
            check(got == want || abs(got - want) <= tol) { "$file ${f[0]} ${f[1]}: $got vs $want" }
            replayed.add(f[0])
            compared++
        }
    }
    check(compared >= 50) { "only $compared reference rows compared" }
    // The C library has the double form only: the data has no float rows.
    val none = Geotech::class.java.methods.map { it.name }.filter { it !in replayed.map(::camel) }
        .filter { !it.contains("\$") }.filter { n -> Geotech::class.java.methods.any { it.name == n && it.returnType == Double::class.javaPrimitiveType } }
        .distinct().sorted()
    println("kotlin replay: $compared reference rows, double only (the library has no float form)")
    println("kotlin replay: no replay data in tests/data for ${none.size} functions: $none")
}

private fun expectError(kind: String, argument: String, call: () -> Unit) {
    try {
        call()
    } catch (e: GeotechException) {
        check(e.kind() == kind && e.argument() == argument) { "wrong error: ${e.kind()} in ${e.argument()}" }
        return
    }
    throw AssertionError("no error for $kind in $argument")
}

/** An invalid input throws GeotechException with the kind and the argument. */
private fun errors() {
    expectError("OutOfRange", "porosity") { Geotech.voidRatioFromPorosity(2.0) }
    expectError("NotFinite", "porosity") { Geotech.voidRatioFromPorosity(Double.POSITIVE_INFINITY) }
    expectError("BadStdDev", "stdDevs") {
        Geotech.voidRatioFromPorosityPropagate(doubleArrayOf(0.4), doubleArrayOf(-1.0), null)
    }
    check(Geotech.voidRatioFromPorosity(0.5) == 1.0) { "void ratio of 0.5" }
    println("kotlin errors: ok")
}

/** The example of kotlin/README.md is the file kotlin/examples/Example.kt, and its output is the shown output. */
private fun page() {
    val text = Files.readString(root().resolve("kotlin/README.md"))
    check(text.contains("<!-- user-page -->")) { "the mark of the user page" }
    check(!text.contains("<!-- package: in preparation -->")) { "the page is still in preparation" }
    val code = Regex("```kotlin\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)
    check(code != null) { "no kotlin block in the page" }
    val file = Files.readString(root().resolve("kotlin/examples/Example.kt"))
    check(code!!.groupValues[1].trim() == file.trim()) { "the kotlin block differs from kotlin/examples/Example.kt" }
    val shown = Regex("```text\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)
    check(shown != null) { "no output block in the page" }
    val old = System.out
    val bytes = ByteArrayOutputStream()
    System.setOut(PrintStream(bytes, true, "UTF-8"))
    try {
        example.main()
    } finally {
        System.setOut(old)
    }
    val got = bytes.toString("UTF-8").trim().replace("\r\n", "\n")
    check(got == shown!!.groupValues[1].trim()) { "the output differs from the page: $got" }
    println("kotlin page example: ok")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test: $name (coverage, replay, errors, page)")
    }
}
