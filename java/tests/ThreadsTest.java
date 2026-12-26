import com.ricemath.geotech.Geotech;
import com.ricemath.geotech.Settings;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the functions at once and get the values of one thread. */
public final class ThreadsTest {
    private ThreadsTest() { }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double want = Geotech.terzaghiBearingCapacity(0.0, 18000.0, 18000.0, 2.0, 0.5, 0, false).qUlt();
        double wantVoid = Geotech.voidRatioFromPorosity(0.4);
        AtomicInteger failures = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                Settings own = Settings.defaults();
                for (int i = 0; i < 500; i++) {
                    double got = Geotech.terzaghiBearingCapacity(0.0, 18000.0, 18000.0, 2.0, 0.5, 0, false).qUlt();
                    if (got != want || Geotech.voidRatioFromPorosity(0.4) != wantVoid
                        || own.get("constants.gravitational_constant").value() != 6.6743E-11) {
                        failures.incrementAndGet();
                    }
                }
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        Check.ok(failures.get() == 0, failures + " wrong results");
        System.out.println("java threads: 4 threads, no wrong result");
    }
}
