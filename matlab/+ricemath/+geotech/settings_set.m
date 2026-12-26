function s = settings_set(s, key, value, std_dev)
% SETTINGS_SET  New settings with one key changed.
%   s = ricemath.geotech.settings_set(s, key, value [, std_dev])
%   s = ricemath.geotech.settings_set(s, key, 'set_name')   takes a named set (a text).
    if ischar(value)
        s = ricemath_geotech_mex('settings_set_named', s, key, value);
    elseif nargin > 3
        s = ricemath_geotech_mex('settings_set', s, key, value, std_dev);
    else
        s = ricemath_geotech_mex('settings_set', s, key, value);
    end
end
