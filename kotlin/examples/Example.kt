package example

import com.ricemath.geotech.kotlin.Geotech
import com.ricemath.geotech.kotlin.GeotechException
import com.ricemath.geotech.kotlin.Measured
import com.ricemath.geotech.kotlin.Settings

fun main() {
    // A strip footing, 2 m wide, on sand: c = 0, q = 18000 Pa, gamma = 18000 N/m3, phi = 30 degrees.
    val phi = Math.toRadians(30.0)
    val b = Geotech.terzaghiBearingCapacity(
        c = 0.0, q = 18000.0, gamma = 18000.0, b = 2.0, phi = phi,
        shape = Geotech.SHAPE_CONTINUOUS, localShear = false,
    )
    println("q_ult = %.0f Pa".format(b.qUlt()))

    // The same call with uncertain numbers: the width is 2.0 m with a standard deviation of 0.1 m.
    val u = Geotech.terzaghiBearingCapacityU(
        c = Measured(0.0), q = Measured(18000.0), gamma = Measured(18000.0),
        b = Measured(2.0, 0.1), phi = Measured(phi),
        shape = Geotech.SHAPE_CONTINUOUS, localShear = false,
    )
    println("q_ult = %.0f Pa, standard deviation %.0f Pa".format(u.value(), u.stdDev()))

    // A settings object holds the constants of the papers. Read the gravitational constant.
    println(Settings.defaults().get("constants.gravitational_constant").value())

    // An error: a porosity of 2 is not valid.
    try {
        Geotech.voidRatioFromPorosity(2.0)
    } catch (e: GeotechException) {
        println("error ${e.kind()} in ${e.argument()}")
    }
}
