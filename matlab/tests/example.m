% The example of matlab/README.md (the gate compares its output with the page).
v = ricemath.geotech.unit_weight_saturated(2.7, 0.6);
printf('%.1f\n', v);
[v, u] = ricemath.geotech.unit_weight_saturated(ricemath.geotech.measured(2.7, 0.02), ricemath.geotech.measured(0.6, 0.05));
printf('%.1f +- %.1f\n', v, u.std_dev);
printf('%.4f\n', ricemath.geotech.void_ratio_from_porosity([0.2 0.5]));
try
    ricemath.geotech.void_ratio_from_porosity(1.5);
catch err
    disp(err.identifier);
    disp(err.message);
end
