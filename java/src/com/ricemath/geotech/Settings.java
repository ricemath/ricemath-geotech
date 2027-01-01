package com.ricemath.geotech;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/**
 * The settings of the library: the constants of the papers. The text parser is the one of the C library.
 */
public final class Settings {
    /** The prefix of the names of the environment variables. */
    public static final String ENV_PREFIX = "RICEMATH_GEOTECH_";
    private static final Object LOCK = new Object();
    private static Settings current;
    private final MemorySegment block;

    private Settings(MemorySegment block) {
        this.block = block;
    }

    /**
     * New settings with the default values.
     *
     * @return the settings
     */
    public static Settings defaults() {
        long size = Native.size("settings_size");
        long align = Native.size("settings_align");
        Settings s = new Settings(Arena.ofAuto().allocate(size, align));
        Native.call("settings_default", s);
        return s;
    }

    /**
     * Settings from the text of a {@code .yml} file on top of the defaults.
     *
     * @param text the text
     * @return the settings
     */
    public static Settings fromYaml(String text) {
        Settings s = defaults();
        s.applyYaml(text);
        return s;
    }

    /**
     * Settings from a {@code .yml} file on top of the defaults.
     *
     * @param path the file
     * @return the settings
     * @throws IOException when the file cannot be read
     */
    public static Settings fromFile(Path path) throws IOException {
        Settings s = defaults();
        s.applyFile(path);
        return s;
    }

    /**
     * Settings from the variables {@code RICEMATH_GEOTECH_*} of the process on top of the defaults.
     *
     * @return the settings
     */
    public static Settings fromEnvironment() {
        return fromEnvironment(System.getenv());
    }

    /**
     * Settings from the variables {@code RICEMATH_GEOTECH_*} of a map on top of the defaults.
     *
     * @param environment the names and values
     * @return the settings
     */
    public static Settings fromEnvironment(Map<String, String> environment) {
        Settings s = defaults();
        s.applyEnvironment(environment);
        return s;
    }

    /**
     * The settings that the calls use when no settings are given.
     *
     * @return the default settings of the process
     */
    public static Settings getDefault() {
        synchronized (LOCK) {
            if (current == null) {
                current = defaults();
            }
            return current;
        }
    }

    /**
     * Set the settings that the calls use when no settings are given.
     *
     * @param settings the new default settings
     */
    public static void setDefault(Settings settings) {
        synchronized (LOCK) {
            current = settings;
        }
    }

    MemorySegment segment() {
        return block;
    }

    /**
     * Read a number by key.
     *
     * @param key the key, for example {@code constants.gravitational_constant}
     * @return the value and the standard deviation
     */
    public Measured get(String key) {
        return (Measured) Native.call("settings_get", this, key, Out.struct(Measured.LAYOUT, Measured::read))[0];
    }

    /**
     * Set a number by key.
     *
     * @param key the key
     * @param value the value
     * @param stdDev the standard deviation
     * @return this
     */
    public Settings set(String key, double value, double stdDev) {
        Native.call("settings_set", this, key, value, stdDev);
        return this;
    }

    /**
     * Set a number by key with no standard deviation.
     *
     * @param key the key
     * @param value the value
     * @return this
     */
    public Settings set(String key, double value) {
        return set(key, value, 0.0);
    }

    /**
     * Set an exact fraction by key, with no standard deviation.
     *
     * @param key the numeric setting key
     * @param numerator the signed numerator, with magnitude at most 2^53
     * @param denominator the positive denominator, at most 2^53
     * @return this
     */
    public Settings setFraction(String key, long numerator, long denominator) {
        Native.call("settings_set_fraction", this, key, numerator, denominator);
        return this;
    }

    /**
     * Set a field from a named set.
     *
     * @param key the key, for example {@code constants}
     * @param setKey the name of the set, for example {@code codata2022}
     * @return this
     */
    public Settings setNamed(String key, String setKey) {
        Native.call("settings_set_named", this, key, setKey);
        return this;
    }

    /**
     * Apply the text of a {@code .yml} file. No setting changes after an error.
     *
     * @param text the text
     * @return the count of applied lines
     */
    public int applyYaml(String text) {
        return (int) (long) (Long) Native.call("settings_apply_yaml", this, text, Out.size())[0];
    }

    /**
     * Apply a {@code .yml} file.
     *
     * @param path the file
     * @return the count of applied lines
     * @throws IOException when the file cannot be read
     */
    public int applyFile(Path path) throws IOException {
        return applyYaml(Files.readString(path, StandardCharsets.UTF_8));
    }

    /**
     * Apply the lines {@code RICEMATH_GEOTECH_*} of the text of a {@code .env} file.
     *
     * @param text the text
     * @return the count of applied lines
     */
    public int applyEnvText(String text) {
        return (int) (long) (Long) Native.call("settings_apply_env_text", this, text, Out.size())[0];
    }

    /**
     * Apply the variables {@code RICEMATH_GEOTECH_*} of a map.
     *
     * @param environment the names and values
     * @return the count of applied variables
     */
    public int applyEnvironment(Map<String, String> environment) {
        int used = 0;
        for (Map.Entry<String, String> e : new TreeMap<>(environment).entrySet()) {
            if (e.getKey().startsWith(ENV_PREFIX)) {
                used += (int) (Integer) Native.call("settings_apply_env_var", this, e.getKey(), e.getValue(),
                    Out.flag())[0];
            }
        }
        return used;
    }

    /**
     * All settings as config text.
     *
     * @return the YAML text
     */
    public String yaml() {
        Object[] first = Native.status("settings_yaml", this, null, 0L, Out.size());
        long n = (Long) first[1];
        return (String) Native.call("settings_yaml", this, Out.cstring(n), n, Out.size())[0];
    }

    /**
     * Write the settings as YAML into a file.
     *
     * @param path the file
     * @throws IOException when the file cannot be written
     */
    public void writeYaml(Path path) throws IOException {
        Files.writeString(path, yaml(), StandardCharsets.UTF_8);
    }

    /**
     * The 64-bit fingerprint of the config text.
     *
     * @return the fingerprint
     */
    public long fingerprint() {
        return (long) (Long) Native.call("settings_fingerprint", this, Out.size())[0];
    }

    /** Check that all settings are in range. */
    public void validate() {
        Native.call("settings_validate", this);
    }

    /**
     * Describe all settings: key, unit, citation, locator and text.
     *
     * @return the list of entries
     */
    public static List<SettingInfo> describe() {
        long count = Native.size("settings_info_count");
        List<SettingInfo> out = new ArrayList<>();
        for (int i = 0; i < count; i++) {
            String[] f = new String[5];
            for (int k = 0; k < 5; k++) {
                f[k] = info(i, k);
            }
            out.add(new SettingInfo(f[0], f[1], f[2], f[3], f[4], false));
        }
        return out;
    }

    private static String info(int index, int field) {
        Object[] first = Native.status("settings_info", (long) index, field, null, 0L, Out.size(), null);
        long n = (Long) first[1];
        return (String) Native.call("settings_info", (long) index, field, Out.cstring(n), n, Out.size(), null)[0];
    }
}
