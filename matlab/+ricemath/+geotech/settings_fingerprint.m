function text = settings_fingerprint(s)
% SETTINGS_FINGERPRINT  The fingerprint (FNV-1a, 64 bit) of the settings as 16 hex digits.
    text = ricemath_geotech_mex('settings_fingerprint', s);
end
