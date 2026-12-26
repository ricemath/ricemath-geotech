// Test program of Ricemath.Geotech. Run: dotnet run --project csharp/tests
// It replays tests/data/*.tsv and spec/config_cases.tsv, reads the C header for the coverage,
// checks the errors, runs four threads and compares the example of csharp/README.md.
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using Ricemath.Geotech;

string root = FindRoot();
int failures = 0, checks = 0;

void Check(bool ok, string what)
{
    checks++;
    if (!ok) { failures++; Console.Error.WriteLine("FAIL: " + what); }
}

double Num(string s) => s switch
{
    "inf" => double.PositiveInfinity,
    "-inf" => double.NegativeInfinity,
    "nan" => double.NaN,
    _ => double.TryParse(s, NumberStyles.Float, CultureInfo.InvariantCulture, out double v) ? v : double.NaN,
};
string Pascal(string n) => string.Concat(n.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
var geotech = typeof(Geotech).GetMethods(BindingFlags.Public | BindingFlags.Static).ToList();

// Replay of the reference files: each row of a plain scalar call gives the value of the file.
int compared = 0;
foreach (string file in Directory.GetFiles(Path.Combine(root, "tests", "data"), "*.tsv").OrderBy(f => f, StringComparer.Ordinal))
{
    foreach (string line in File.ReadAllLines(file))
    {
        string[] f = line.Split('\t');
        if (f.Length < 3 || f[0] == "name") continue;
        if (!double.TryParse(f[2], NumberStyles.Float, CultureInfo.InvariantCulture, out double want)) continue;
        if (f[1].Split(';').Any(x => x != "inf" && x != "-inf" && x != "nan" && !double.TryParse(x, NumberStyles.Float, CultureInfo.InvariantCulture, out _))) continue;
        double[] nums = f[1].Split(';').Select(Num).ToArray();
        var m = geotech.FirstOrDefault(x => x.Name == Pascal(f[0]) && x.ReturnType == typeof(double));
        if (m == null) continue;
        var ps = m.GetParameters();
        object?[] callArgs;
        if (ps.Length > 0 && ps[0].ParameterType == typeof(Slice[]) && f[0] == "fellenius_slices")
        {
            var slices = new Slice[nums.Length / 6];
            for (int i = 0; i < slices.Length; i++)
                slices[i] = new Slice(nums[6 * i], nums[6 * i + 1], nums[6 * i + 2], nums[6 * i + 3], nums[6 * i + 4], nums[6 * i + 5]);
            callArgs = new object?[] { slices };
        }
        else if (ps.Count(p => p.ParameterType == typeof(double)) == nums.Length && ps.All(p => p.ParameterType == typeof(double) || p.HasDefaultValue))
            callArgs = ps.Select((p, i) => p.ParameterType == typeof(double) ? (object?)nums[i] : null).ToArray();
        else continue;
        double got;
        try { got = (double)m.Invoke(null, callArgs)!; }
        catch (Exception e) { Check(false, $"{Path.GetFileName(file)} {f[0]} {f[1]}: {e.InnerException?.Message ?? e.Message}"); continue; }
        Check(got == want || Math.Abs(got - want) <= 1e-9 * Math.Max(Math.Abs(want), 1e-300), $"{f[0]} {f[1]}: {got} vs {want}");
        compared++;
    }
}
Check(compared >= 50, $"only {compared} reference rows compared");

// Coverage: each function of the C header has a method; each `_u` and `_propagate` form too.
string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_geotech.h"));
var names = Regex.Matches(header, @"(?:int32_t|size_t) rm_geotech_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
Check(names.Count > 0, "no function found in the header");
foreach (string n in names)
{
    bool found = n.StartsWith("settings_")
        ? typeof(Settings).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.Instance).Any(x => x.Name == Pascal(n["settings_".Length..]))
        : geotech.Any(x => x.Name == Pascal(n));
    Check(found, "no method for " + n);
}
Check(names.Any(n => n.EndsWith("_u")) && names.Any(n => n.EndsWith("_propagate")), "header has no uncertain forms");
foreach (string module in new[] { "soil", "bearing", "wall", "settlement", "slope", "pile", "liquefaction" })
    Check(File.Exists(Path.Combine(root, "tests", module + ".rs")), "module test missing: " + module);

// Errors: one invalid input (not a number, empty arrays) for each generated function.
int errors = 0;
foreach (var m in geotech)
{
    var callArgs = m.GetParameters().Select(p =>
        p.ParameterType == typeof(double) ? (object?)double.NaN :
        p.ParameterType == typeof(Measured) ? new Measured(double.NaN, 0.0) :
        p.ParameterType == typeof(double[]) ? (p.Name is "correlation" or "gradient" ? null : new[] { double.NaN }) :
        p.ParameterType == typeof(Slice[]) ? Array.Empty<Slice>() :
        p.ParameterType == typeof(WallForce[]) ? Array.Empty<WallForce>() :
        p.ParameterType == typeof(string) ? "no_such_set" :
        p.ParameterType == typeof(int) ? 0 :
        p.ParameterType == typeof(uint) ? 0u :
        p.ParameterType == typeof(bool) ? false :
        p.ParameterType == typeof(Shape) ? Shape.Continuous :
        p.ParameterType == typeof(Settings) ? Settings.Current : null).ToArray();
    try { m.Invoke(null, callArgs); Check(false, m.Name + " accepted an invalid input"); }
    catch (TargetInvocationException e) when (e.InnerException is GeotechException) { errors++; }
    catch (Exception e) { Check(false, m.Name + ": " + (e.InnerException ?? e)); }
}
Check(errors == geotech.Count, $"{errors} of {geotech.Count} functions gave an error");
{
    var e = Assert<GeotechException>(() => Geotech.VoidRatioFromPorosity(2.0));
    Check(e != null && e.Kind == ErrorKind.OutOfRange && e.Argument.Length > 0, "error fields: " + e?.Kind + "/" + e?.Argument + "/" + e?.Reason);
    var b = Assert<GeotechException>(() => Geotech.VoidRatioFromPorosityBatch(new[] { 0.3, 2.0 }));
    Check(b != null && b.BadIndex == 1, "batch bad index");
    var nan = Assert<GeotechException>(() => Geotech.VoidRatioFromPorosityU(new Measured(0.3, -1.0)));
    Check(nan != null && nan.Kind == ErrorKind.BadStdDev, "negative std dev");
}

// Uncertain numbers.
{
    Uncertain u = Geotech.VoidRatioFromPorosityU(new Measured(0.375, 0.01));
    Check(Math.Abs(u.Value - 0.6) < 1e-12 && Math.Abs(u.StdDev - 2.56 * 0.01) < 1e-12, "void ratio from porosity with uncertainty");
    Uncertain p = Geotech.VoidRatioFromPorosityPropagate(new[] { 0.375 }, new[] { 0.01 }, null, null);
    Check(p.Value == u.Value && Math.Abs(p.StdDev - u.StdDev) < 1e-15, "propagate agrees with _u");
    var g = new double[1];
    Geotech.VoidRatioFromPorosityPropagate(new[] { 0.375 }, new[] { 0.01 }, null, g);
    Check(Math.Abs(g[0] - 2.56) < 1e-12, "gradient");
    Check(Assert<GeotechException>(() => Geotech.VoidRatioFromPorosityPropagate(new[] { 0.375 }, new[] { 0.01, 0.02 })) != null, "length check");
}

// Settings: spec/config_cases.tsv.
int cases = 0;
foreach (string line in File.ReadAllLines(Path.Combine(root, "spec", "config_cases.tsv")))
{
    if (line.Length == 0 || line.StartsWith('#')) continue;
    string[] c = line.Split('\t');
    string text = c[2].Replace("\\n", "\n").Replace("\\r", "\r").Replace("\\t", "\t");
    using var s = new Settings();
    string[] words = c[3].Split(' ');
    try
    {
        int n = c[1] == "yaml" ? s.ApplyYaml(text) : s.ApplyEnvText(text);
        Check(words[0] == "ok" && n == int.Parse(words[1]), $"{c[0]}: expected {c[3]}, got ok {n}");
    }
    catch (GeotechException e)
    {
        Check(words[0] == "error" && e.Kind.ToString() == "Cfg" + words[1], $"{c[0]}: expected {c[3]}, got {e.Kind}");
        if (words.Length > 2) Check(e.Line == int.Parse(words[2]), $"{c[0]}: line {e.Line}");
    }
    foreach (string chk in (c.Length > 4 ? c[4] : "").Split(';', StringSplitOptions.RemoveEmptyEntries))
    {
        string[] kv = chk.Split('=');
        string[] vs = kv[1].Split(' ');
        Measured got = s.Get(kv[0]);
        Check(got.Value == Num(vs[0]) && got.StdDev == Num(vs[1]), $"{c[0]}: {kv[0]}");
    }
    cases++;
}
Check(cases >= 41, $"only {cases} config cases");
{
    using var s = new Settings();
    s.Set("constants.gravitational_constant", 6.7e-11, 1e-14);
    using var t = new Settings();
    t.ApplyYaml(s.Yaml());
    Check(s.Fingerprint() == t.Fingerprint() && t.Get("constants.gravitational_constant").StdDev == 1e-14, "yaml round trip");
    Check(new Settings().Fingerprint() != s.Fingerprint(), "fingerprint changes");
    string path = Path.GetTempFileName();
    File.WriteAllText(path, s.Yaml());
    Check(Settings.FromFile(path).Fingerprint() == s.Fingerprint(), "settings from a file");
    File.Delete(path);
    var env = new Dictionary<string, string> { ["RICEMATH_GEOTECH_CONSTANTS__GRAVITATIONAL_CONSTANT"] = "6.7e-11", ["PATH"] = "x" };
    Check(Settings.FromEnvironment(env).Get("constants.gravitational_constant").Value == 6.7e-11, "settings from variables");
    Settings.SetDefault(s);
    Check(Settings.Current.Fingerprint() == s.Fingerprint(), "set the default");
    Settings.SetDefault(new Settings());
    Check(Settings.Describe().Count == Settings.InfoCount() && Settings.InfoCount() > 0, "describe");
    Check(Assert<GeotechException>(() => s.Set("no.such.key", 1.0)) != null, "unknown key");
    s.Validate();
}

// Four threads give the same bits.
{
    double want = Geotech.UnitWeightDry(2.65, 0.6);
    var results = new double[4];
    var threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
    {
        double r = 0;
        for (int k = 0; k < 2000; k++) r = Geotech.UnitWeightDry(2.65, 0.6);
        results[i] = r;
    })).ToList();
    threads.ForEach(t => t.Start());
    threads.ForEach(t => t.Join());
    Check(results.All(r => r == want), "four threads");
}

// The page example: the code and the output of csharp/README.md.
{
    string output = PageExample.Run();
    string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
    Check(readme.Contains("<!-- user-page -->"), "user page mark");
    string src = File.ReadAllText(Path.Combine(root, "csharp", "tests", "PageExample.cs"));
    string code = Regex.Match(src, @"// example-begin\r?\n(.*?)// example-end", RegexOptions.Singleline).Groups[1].Value;
    string Norm(string s) => string.Join("\n", s.Split('\n').Select(l => l.Trim()).Where(l => l.Length > 0));
    Check(Norm(readme).Contains(Norm(code)), "the code of the example is in the page");
    Check(Norm(readme).Contains(Norm(output)), "the output of the example is in the page:\n" + output);
    foreach (string n in names.Where(n => !n.StartsWith("settings_") && !n.EndsWith("_u") && !n.EndsWith("_propagate") && !n.EndsWith("_batch") && !n.EndsWith("_with")))
        Check(readme.Contains($"`{Pascal(n)}`"), "page does not list " + Pascal(n));
}

Console.WriteLine($"csharp tests: {checks} checks, {compared} reference rows, {cases} config cases, {failures} failures");
return failures == 0 ? 0 : 1;

static T? Assert<T>(Action a) where T : Exception
{
    try { a(); return null; } catch (T e) { return e; }
}

static string FindRoot()
{
    for (string? d = AppContext.BaseDirectory; d != null; d = Path.GetDirectoryName(d))
        if (File.Exists(Path.Combine(d, "capi", "include", "ricemath_geotech.h"))) return d;
    throw new InvalidOperationException("repository root not found");
}
