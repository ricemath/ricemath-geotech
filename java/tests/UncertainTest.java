import com.ricemath.geotech.Geotech;
import com.ricemath.geotech.GeotechException;
import com.ricemath.geotech.Measured;
import com.ricemath.geotech.Propagated;
import com.ricemath.geotech.Results;
import com.ricemath.geotech.Uncertain;

/** The uncertain forms: exact input gives the plain value; standard deviation, correlation, errors. */
public final class UncertainTest {
    private UncertainTest() { }

    /**
     * Run the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double phi = Math.toRadians(30.0);
        Results.Bearing plain = Geotech.terzaghiBearingCapacity(5000.0, 10000.0, 18000.0, 2.0, phi, 1, false);
        Uncertain exact = Geotech.terzaghiBearingCapacityU(new Measured(5000.0), new Measured(10000.0),
            new Measured(18000.0), new Measured(2.0), new Measured(phi), 1, false);
        Check.ok(exact.value() == plain.qUlt() && exact.stdDev() == 0.0, "exact input: " + exact);
        Uncertain wide = Geotech.terzaghiBearingCapacityU(new Measured(5000.0, 500.0), new Measured(10000.0),
            new Measured(18000.0), new Measured(2.0, 0.1), new Measured(phi), 1, false);
        Check.ok(wide.stdDev() > 0.0 && wide.value() == plain.qUlt(), "standard deviation: " + wide);
        double[] values = {5000.0, 10000.0, 18000.0, 2.0, phi};
        double[] sd = {500.0, 0.0, 0.0, 0.1, 0.0};
        Propagated p = Geotech.terzaghiBearingCapacityPropagate(values, sd, null, 1, false);
        Check.ok(p.gradient().length == 5, "gradient length");
        Check.ok(Math.abs(p.result().stdDev() - wide.stdDev()) <= 1e-9 * wide.stdDev(), "propagate equals the u form");
        double[][] rho = {{1, 0.5, 0, 0, 0}, {0.5, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}};
        Propagated c = Geotech.terzaghiBearingCapacityPropagate(values, new double[] {500, 1000, 0, 0.1, 0}, rho, 1, false);
        Check.ok(c.result().stdDev() > 0.0, "correlated result");
        try {
            Geotech.terzaghiBearingCapacityPropagate(values, new double[] {-1, 0, 0, 0, 0}, null, 1, false);
            Check.ok(false, "negative standard deviation gave no error");
        } catch (GeotechException e) {
            Check.ok(e.kind().equals("BadStdDev"), e.kind());
        }
        try {
            Geotech.terzaghiBearingCapacityPropagate(values, new double[] {0, 0, 0, 0, 0}, new double[][] {{1.0}}, 1, false);
            Check.ok(false, "wrong correlation gave no error");
        } catch (GeotechException e) {
            Check.ok(e.kind().equals("BadCorrelation"), e.kind());
        }
        System.out.println("java uncertain: ok");
    }
}
