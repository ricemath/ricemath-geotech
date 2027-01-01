function s = settings_set_fraction(s, key, num, den)
% SETTINGS_SET_FRACTION  New settings with one exact fraction and zero standard deviation.
%   s = ricemath.geotech.settings_set_fraction(s, key, num, den)
%   num and den are real scalar double integers or int64 values, at most 2^53 in
%   magnitude; den is positive. Invalid inputs raise a settings error.
    s = ricemath_geotech_mex('settings_set_fraction', s, key, num, den);
end
