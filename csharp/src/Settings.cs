using System.Runtime.InteropServices;
using System.Text;

namespace Ricemath.Geotech;

/// <summary>All settings of the library. `new Settings()` gives the defaults. Not thread safe while it changes.</summary>
public sealed unsafe class Settings : IDisposable
{
    private void* _ptr;
    private static readonly object Lock = new();
    private static Settings _current = new();

    /// <summary>The settings that a call uses when it gets none.</summary>
    public static Settings Current { get { lock (Lock) return _current; } }

    internal void* Pointer => _ptr;

    public Settings()
    {
        _ptr = NativeMemory.AlignedAlloc(Size(), Align());
        NativeDetail d = default;
        Check(Native.rm_geotech_settings_default(_ptr, &d), &d);
    }

    ~Settings() => Free();

    public void Dispose() { Free(); GC.SuppressFinalize(this); }

    private void Free()
    {
        if (_ptr != null) { NativeMemory.AlignedFree(_ptr); _ptr = null; }
    }

    private static void Check(int status, NativeDetail* d)
    {
        if (status != 0) throw GeotechException.From(status, d, null);
    }

    public static nuint Size() => Native.rm_geotech_settings_size();
    public static nuint Align() => Native.rm_geotech_settings_align();

    /// <summary>A new settings object with the default values.</summary>
    public static Settings Default() => new();

    /// <summary>Replace the settings that a call uses when it gets none (a copy of `settings`).</summary>
    public static void SetDefault(Settings settings)
    {
        var copy = new Settings();
        Buffer.MemoryCopy(settings._ptr, copy._ptr, (long)Size(), (long)Size());
        lock (Lock) _current = copy;
    }

    public Measured Get(string key)
    {
        byte[] k = Encoding.UTF8.GetBytes(key);
        NativeDetail d = default;
        Measured m = default;
        int st;
        fixed (byte* pk = k) st = Native.rm_geotech_settings_get(_ptr, pk, (nuint)k.Length, &m, &d);
        Check(st, &d);
        return m;
    }

    public void Set(string key, double value, double stdDev = 0.0)
    {
        byte[] k = Encoding.UTF8.GetBytes(key);
        NativeDetail d = default;
        int st;
        fixed (byte* pk = k) st = Native.rm_geotech_settings_set(_ptr, pk, (nuint)k.Length, value, stdDev, &d);
        Check(st, &d);
    }

    public void SetFraction(string key, long numerator, long denominator)
    {
        byte[] k = Encoding.UTF8.GetBytes(key);
        NativeDetail d = default;
        int st;
        fixed (byte* pk = k) st = Native.rm_geotech_settings_set_fraction(_ptr, pk, (nuint)k.Length, numerator, denominator, &d);
        Check(st, &d);
    }

    public void SetNamed(string key, string setKey)
    {
        byte[] k = Encoding.UTF8.GetBytes(key), s = Encoding.UTF8.GetBytes(setKey);
        NativeDetail d = default;
        int st;
        fixed (byte* pk = k, ps = s) st = Native.rm_geotech_settings_set_named(_ptr, pk, (nuint)k.Length, ps, (nuint)s.Length, &d);
        Check(st, &d);
    }

    private int Apply(string text, bool yaml)
    {
        byte[] t = Encoding.UTF8.GetBytes(text);
        NativeDetail d = default;
        nuint applied = 0;
        int st;
        fixed (byte* pt = t)
            st = yaml ? Native.rm_geotech_settings_apply_yaml(_ptr, pt, (nuint)t.Length, &applied, &d)
                      : Native.rm_geotech_settings_apply_env_text(_ptr, pt, (nuint)t.Length, &applied, &d);
        Check(st, &d);
        return (int)applied;
    }

    /// <summary>Apply the section `geotech` of a YAML text; gives the number of lines applied.</summary>
    public int ApplyYaml(string text) => Apply(text, true);

    /// <summary>Apply the `RICEMATH_GEOTECH_*` lines of a .env text.</summary>
    public int ApplyEnvText(string text) => Apply(text, false);

    /// <summary>Apply one environment variable; false when the name is not for this library.</summary>
    public bool ApplyEnvVar(string name, string value)
    {
        byte[] n = Encoding.UTF8.GetBytes(name), v = Encoding.UTF8.GetBytes(value);
        NativeDetail d = default;
        int used = 0, st;
        fixed (byte* pn = n, pv = v)
            st = Native.rm_geotech_settings_apply_env_var(_ptr, pn, (nuint)n.Length, pv, (nuint)v.Length, &used, &d);
        Check(st, &d);
        return used != 0;
    }

    /// <summary>Apply the variables `RICEMATH_GEOTECH_*` of the process (or of `environment`).</summary>
    public int ApplyEnvironment(IDictionary<string, string>? environment = null)
    {
        int count = 0;
        if (environment == null)
        {
            foreach (System.Collections.DictionaryEntry e in Environment.GetEnvironmentVariables())
                if (e.Key is string k && k.StartsWith("RICEMATH_GEOTECH_", StringComparison.Ordinal) && ApplyEnvVar(k, (string?)e.Value ?? ""))
                    count++;
        }
        else
        {
            foreach (var e in environment)
                if (ApplyEnvVar(e.Key, e.Value)) count++;
        }
        return count;
    }

    public int ApplyFile(string path) => ApplyYaml(File.ReadAllText(path));

    public static Settings FromFile(string path) { var s = new Settings(); s.ApplyFile(path); return s; }

    public static Settings FromEnvironment(IDictionary<string, string>? environment = null)
    {
        var s = new Settings();
        s.ApplyEnvironment(environment);
        return s;
    }

    /// <summary>The settings as YAML text.</summary>
    public string Yaml()
    {
        NativeDetail d = default;
        nuint need = 0;
        int st = Native.rm_geotech_settings_yaml(_ptr, null, 0, &need, &d);
        if (st != (int)ErrorKind.BufferTooSmall) Check(st, &d);
        byte[] buf = new byte[(int)need];
        fixed (byte* pb = buf) st = Native.rm_geotech_settings_yaml(_ptr, pb, need, &need, &d);
        Check(st, &d);
        return Encoding.UTF8.GetString(buf, 0, (int)need - 1);
    }

    public ulong Fingerprint()
    {
        NativeDetail d = default;
        ulong v = 0;
        Check(Native.rm_geotech_settings_fingerprint(_ptr, &v, &d), &d);
        return v;
    }

    /// <summary>Throws GeotechException when a setting is outside its range.</summary>
    public void Validate()
    {
        NativeDetail d = default;
        Check(Native.rm_geotech_settings_validate(_ptr, &d), &d);
    }

    public static int InfoCount() => (int)Native.rm_geotech_settings_info_count();

    /// <summary>One text of the entry `index` of the description, and whether the default is exact.</summary>
    public static string Info(int index, InfoField field, out bool exact)
    {
        NativeDetail d = default;
        nuint need = 0;
        int ex = 0;
        byte[] buf = new byte[512];
        int st;
        fixed (byte* pb = buf) st = Native.rm_geotech_settings_info((nuint)index, (int)field, pb, (nuint)buf.Length, &need, &ex, &d);
        Check(st, &d);
        exact = ex != 0;
        return Encoding.UTF8.GetString(buf, 0, Math.Max(0, (int)need - 1));
    }

    /// <summary>The description of every setting.</summary>
    public static IReadOnlyList<SettingInfo> Describe()
    {
        var list = new List<SettingInfo>();
        for (int i = 0; i < InfoCount(); i++)
        {
            string key = Info(i, InfoField.Key, out bool exact);
            list.Add(new SettingInfo(key, Info(i, InfoField.Unit, out _), Info(i, InfoField.Citation, out _),
                Info(i, InfoField.Locator, out _), Info(i, InfoField.Text, out _), exact));
        }
        return list;
    }
}
