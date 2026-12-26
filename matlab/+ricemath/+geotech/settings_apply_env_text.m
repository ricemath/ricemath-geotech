function [s, applied] = settings_apply_env_text(s, text)
% SETTINGS_APPLY_ENV_TEXT  Apply the lines RICEMATH_GEOTECH_* of the text of a .env file.
    [s, applied] = ricemath_geotech_mex('settings_apply_env_text', s, text);
end
