package com.ricemath.geotech;

/**
 * A warning of an uncertain result.
 *
 * @param kind {@code NearLimit} or {@code OutsideCalibration}
 * @param input the name of the input that causes the warning
 */
public record Warning(String kind, String input) { }
