function ok = settings_validate(s)
% SETTINGS_VALIDATE  True when all settings are in their ranges; an error names the first that is not.
    ok = ricemath_geotech_mex('settings_validate', s) == 1;
end
