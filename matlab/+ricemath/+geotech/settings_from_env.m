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
    % The keys are the lines of the YAML text of the defaults (a section has no value).
    lines = strsplit(ricemath_geotech_mex('settings_yaml', s), "\n");
    section = '';
    for i = 2:numel(lines)
        sec = regexp(lines{i}, '^ +([A-Za-z0-9_]+):\s*(#.*)?$', 'tokens', 'once');
        if ~isempty(sec)
            section = sec{1};
            continue
        end
        tok = regexp(lines{i}, '^( +)([A-Za-z0-9_]+):\s+[^#\s]', 'tokens', 'once');
        if isempty(tok)
            continue
        end
        key = tok{2};
        if numel(tok{1}) >= 4 && ~isempty(section)
            key = [section '.' key];
        end
        if strcmp(key, 'constants.set')
            key = 'constants';
        end
        name = ['RICEMATH_GEOTECH_' upper(strrep(key, '.', '__'))];
        value = getenv(name);
        if ~isempty(value)
            s = ricemath_geotech_mex('settings_apply_env_var', s, name, value);
        end
    end
end
