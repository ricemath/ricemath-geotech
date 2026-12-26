function s = settings(new)
% SETTINGS  The settings that a call uses when it has no 'settings' argument.
%   s = ricemath.geotech.settings()      gives the current default settings.
%   ricemath.geotech.settings(s)         makes s the default.
    persistent current
    if isempty(current)
        current = ricemath_geotech_mex('settings_default');
    end
    if nargin > 0
        if ~isa(new, 'uint8') || numel(new) ~= numel(current)
            error('ricemath:geotech:length', 'settings: not a settings value');
        end
        current = new;
    end
    s = current;
end
