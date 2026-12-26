package com.ricemath.geotech;

/**
 * The result of a {@code ...Propagate} call.
 *
 * @param result the uncertain result
 * @param gradient the derivative of the result by each input
 */
public record Propagated(Uncertain result, double[] gradient) { }
