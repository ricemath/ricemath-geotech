function s = settings_from_env(environ)
% SETTINGS_FROM_ENV  The default settings with the variables RICEMATH_GEOTECH_* applied.
%   s = ricemath.geotech.settings_from_env()          reads the environment.
%   s = ricemath.geotech.settings_from_env(environ)   reads a struct: a field for each variable.
    s = ricemath.geotech.settings_defaults();
    if nargin > 0
        names = sort(fieldnames(environ));
        for i = 1:numel(names)
            if strncmp(names{i}, 'RICEMATH_GEOTECH_', 17)
                s = ricemath_geotech_mex('settings_apply_env_var', s, names{i}, environ.(names{i}));
            end
        end
        return
    end
    info = ricemath_geotech_mex('settings_info');
    for i = 1:size(info, 1)
        base = ['RICEMATH_GEOTECH_' upper(strrep(info{i, 1}, '.', '__'))];
        for suffix = {'', '_SD'}
            name = [base suffix{1}];
            value = getenv(name);
            if ~isempty(value)
                s = ricemath_geotech_mex('settings_apply_env_var', s, name, value);
            end
        end
    end
end
