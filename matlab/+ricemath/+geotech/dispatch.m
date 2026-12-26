function varargout = dispatch(name, varargin)
% DISPATCH  Internal: call one function of the library through the MEX gateway.
%   The generated files of this package call it; a user calls the function itself.
    [info, ~, prop_key] = ricemath_geotech_mex('arity', name);
    n = info(1);
    uses_settings = info(2) == 1;
    args = varargin;
    settings = [];
    corr = [];
    while numel(args) > n
        if numel(args) < n + 2 || ~ischar(args{n + 1})
            error('ricemath:geotech:length', 'arguments: %d inputs are needed for %s', n, name);
        end
        switch args{n + 1}
            case 'settings'
                settings = args{n + 2};
            case 'correlation'
                corr = args{n + 2};
            otherwise
                error('ricemath:geotech:unknown_key', '%s: unknown option', args{n + 1});
        end
        args(n + 1:n + 2) = [];
    end
    if numel(args) < n
        error('ricemath:geotech:length', 'arguments: %d inputs are needed for %s', n, name);
    end
    if uses_settings && isempty(settings)
        settings = ricemath.geotech.settings();
    end
    measured = cellfun(@isstruct, args);
    if nargout <= 1 && ~any(measured) && isempty(corr)
        varargout{1} = ricemath_geotech_mex('plain', name, settings, args{:});
        return
    end
    vals = cell(1, n);
    sds = cell(1, n);
    for i = 1:n
        if isstruct(args{i})
            vals{i} = args{i}.value;
            sds{i} = args{i}.std_dev;
        else
            vals{i} = args{i};
            sds{i} = 0;
        end
    end
    if ~isempty(corr)
        v = zeros(n, 1);
        s = zeros(n, 1);
        for i = 1:n
            if numel(vals{i}) ~= 1
                error('ricemath:geotech:length', '%s: the correlation form takes single numbers', 'arguments');
            end
            v(i) = vals{i};
            s(i) = sds{i}(1);
        end
        if ~isempty(prop_key)
            % The form has one more input, first: the setting of this name, with its standard deviation.
            [sv, ssd] = ricemath.geotech.settings_get(settings, prop_key);
            v = [sv; v];
            s = [ssd; s];
        end
        [value, sd, wk, wi, grad] = ricemath_geotech_mex('propagate', name, settings, v, s, corr);
        extra = {'gradient', grad};
    else
        pairs = [vals; sds];
        [value, sd, wk, wi] = ricemath_geotech_mex('uncertain', name, settings, pairs{:});
        extra = {};
    end
    varargout{1} = value;
    if nargout > 1
        kinds = {'', 'near_limit', 'outside_calibration'};
        first = max(wk(:));
        varargout{2} = struct('std_dev', sd, 'warning', kinds{first + 1}, 'warning_input', wi, extra{:});
    end
end
