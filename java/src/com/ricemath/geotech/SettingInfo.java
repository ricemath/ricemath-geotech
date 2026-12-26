package com.ricemath.geotech;

/**
 * The description of one setting.
 *
 * @param key the key
 * @param unit the unit
 * @param citation the source
 * @param locator the place in the source
 * @param text the explanation
 * @param exact true when the default has no standard deviation
 */
public record SettingInfo(String key, String unit, String citation, String locator, String text, boolean exact) { }
