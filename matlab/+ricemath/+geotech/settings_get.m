function [value, std_dev] = settings_get(s, key)
% SETTINGS_GET  A number of the settings and its standard deviation, by key.
    [value, std_dev] = ricemath_geotech_mex('settings_get', s, key);
end
