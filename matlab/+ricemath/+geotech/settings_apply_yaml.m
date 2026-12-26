function [s, applied] = settings_apply_yaml(s, text)
% SETTINGS_APPLY_YAML  Apply the section 'geotech' of the text of a .yml file.
    [s, applied] = ricemath_geotech_mex('settings_apply_yaml', s, text);
end
