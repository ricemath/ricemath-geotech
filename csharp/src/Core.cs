using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Ricemath.Geotech;

/// <summary>Finds the C library: RICEMATH_GEOTECH_LIB, the folder of the assembly, or target/ of the source folder.</summary>
internal static class Library
{
    internal const string Name = "ricemath_geotech_capi";

    [ModuleInitializer]
    internal static void Init() =>
        NativeLibrary.SetDllImportResolver(typeof(Library).Assembly, Resolve);

    private static string PackageRid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, System.Reflection.Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Name) return IntPtr.Zero;
        string file = OperatingSystem.IsWindows() ? Name + ".dll"
            : OperatingSystem.IsMacOS() ? "lib" + Name + ".dylib" : "lib" + Name + ".so";
        var candidates = new List<string>();
        string? env = Environment.GetEnvironmentVariable("RICEMATH_GEOTECH_LIB");
        if (!string.IsNullOrEmpty(env)) candidates.Add(env);
        candidates.Add(Path.Combine(AppContext.BaseDirectory, file));
        candidates.Add(Path.Combine(AppContext.BaseDirectory, "runtimes", PackageRid(), "native", file));
        for (string? dir = AppContext.BaseDirectory; dir != null; dir = Path.GetDirectoryName(dir))
        {
            candidates.Add(Path.Combine(dir, "target", "release", file));
            candidates.Add(Path.Combine(dir, "target", "debug", file));
        }
        foreach (string c in candidates)
            if (File.Exists(c) && NativeLibrary.TryLoad(c, out IntPtr handle)) return handle;
        return IntPtr.Zero;
    }
}

/// <summary>An error of the library: the kind, the argument and the reason.</summary>
public sealed class GeotechException : Exception
{
    public ErrorKind Kind { get; }
    public string Argument { get; }
    public string Reason { get; }
    /// <summary>The line of a config text, or 0.</summary>
    public int Line { get; }
    /// <summary>The index of the bad element of a batch call, or null.</summary>
    public long? BadIndex { get; }

    public GeotechException(ErrorKind kind, string argument, string reason, int line = 0, long? badIndex = null)
        : base($"{kind}: {(argument.Length > 0 ? argument + ": " : "")}{reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
        Line = line;
        BadIndex = badIndex;
    }

    internal static unsafe GeotechException From(int status, NativeDetail* d, long? badIndex)
    {
        int kind = d->Kind != 0 ? d->Kind : status;
        string arg = Text(d->Argument, 32);
        string reason = Text(d->Reason, 48);
        return new GeotechException((ErrorKind)kind, arg, reason, (int)d->Line, badIndex);
    }

    internal static unsafe string Text(byte* p, int cap)
    {
        int n = 0;
        while (n < cap && p[n] != 0) n++;
        return System.Text.Encoding.UTF8.GetString(p, n);
    }
}

/// <summary>A result with a standard deviation. `Warning` is None when there is no warning.</summary>
public readonly record struct Uncertain(double Value, double StdDev, WarningKind Warning, string WarningInput)
{
    internal static unsafe Uncertain From(NativeUncertain* u) =>
        new(u->Value, u->StdDev, (WarningKind)u->WarningKind, GeotechException.Text(u->WarningInput, 32));

    public override string ToString() =>
        $"{Value} +/- {StdDev}" + (Warning == WarningKind.None ? "" : $" (warning: {Warning}: {WarningInput})");
}

/// <summary>One entry of the settings description.</summary>
public readonly record struct SettingInfo(string Key, string Unit, string Citation, string Locator, string Text, bool Exact);
