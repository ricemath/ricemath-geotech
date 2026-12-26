using Ricemath.Geotech;

/// <summary>The example of csharp/README.md. The test compares the page with this code and its output.</summary>
internal static class PageExample
{
    internal static string Run()
    {
        var output = new System.Text.StringBuilder();
        // example-begin
        double weight = Geotech.UnitWeightDry(2.65, 0.6);
        output.AppendLine($"dry unit weight: {weight:F1} N/m3");
        Uncertain e = Geotech.VoidRatioFromPorosityU(new Measured(0.375, 0.01));
        output.AppendLine($"void ratio: {e.Value:F3} +/- {e.StdDev:F4}");
        try
        {
            Geotech.VoidRatioFromPorosity(2.0);
        }
        catch (GeotechException error)
        {
            output.AppendLine($"error: {error.Kind}, argument {error.Argument}");
        }
        // example-end
        return output.ToString();
    }
}
