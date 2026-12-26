import com.ricemath.geotech.Geotech;
import com.ricemath.geotech.GeotechException;
import com.ricemath.geotech.Measured;
import com.ricemath.geotech.Results;
import com.ricemath.geotech.Settings;
import com.ricemath.geotech.Uncertain;

/** The example of java/README.md. */
public final class Example {
    private Example() { }

    /**
     * Run the example.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        // A strip footing, 2 m wide, on sand: c = 0, q = 18000 Pa, gamma = 18000 N/m3, phi = 30 degrees.
        double phi = Math.toRadians(30.0);
        Results.Bearing b = Geotech.terzaghiBearingCapacity(0.0, 18000.0, 18000.0, 2.0, phi,
            Geotech.SHAPE_CONTINUOUS, false);
        System.out.printf("q_ult = %.0f Pa%n", b.qUlt());

        // The same call with uncertain numbers: the width is 2.0 m with a standard deviation of 0.1 m.
        Uncertain u = Geotech.terzaghiBearingCapacityU(new Measured(0.0), new Measured(18000.0),
            new Measured(18000.0), new Measured(2.0, 0.1), new Measured(phi), Geotech.SHAPE_CONTINUOUS, false);
        System.out.printf("q_ult = %.0f Pa, standard deviation %.0f Pa%n", u.value(), u.stdDev());

        // A settings object holds the constants of the papers. Read the gravitational constant, in N m2/kg2.
        Settings s = Settings.defaults();
        System.out.println(s.get("constants.gravitational_constant").value());

        // An error: a porosity of 2 is not valid.
        try {
            Geotech.voidRatioFromPorosity(2.0);
        } catch (GeotechException e) {
            System.out.println("error " + e.kind() + " in " + e.argument());
        }
    }
}
