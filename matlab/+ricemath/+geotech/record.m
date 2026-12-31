function varargout = record(name, defaults, choices, extra, varargin)
% RECORD  Internal: call a function with an array, a text, a choice or a record through the MEX gateway.
%   The generated files of this package call it; a user calls the function itself.
%   defaults: {name, value, ...} for the inputs that can be left out at the end.
%   choices: {name, {text, number, ...}, ...} for the inputs that are a name in text.
%   extra: the names of the whole-number inputs that follow the measured inputs (for the uncertain forms).
    [info, argnames] = ricemath_geotech_mex('record_arity', name);
    n_in = info(1);
    uses_settings = info(2) == 1;
    n_meas = info(5);
    names = strsplit(argnames, ';');
    n = numel(names);
    table_option = n_in > n;
    args = varargin;
    settings = [];
    corr = [];
    calibration = '';
    % options at the end: a text and a value after the inputs
    while numel(args) > 0 && numel(args) >= 2 && ischar(args{end - 1}) && any(strcmp(args{end - 1}, {'settings', 'correlation', 'calibration'})) ...
            && ~(strcmp(name, 'magnitude_scaling_factor_set') && numel(args) == 2)
        switch args{end - 1}
            case 'settings'
                settings = args{end};
            case 'correlation'
                corr = args{end};
            case 'calibration'
                if ~table_option
                    error('ricemath:geotech:unknown_key', 'calibration: this function has no calibration option');
                end
                calibration = args{end};
        end
        args(end - 1:end) = [];
    end
    for i = 1:2:numel(defaults)
        k = find(strcmp(names, defaults{i}));
        if numel(args) < k
            args{k} = defaults{i + 1};
        end
    end
    if numel(args) ~= n
        error('ricemath:geotech:length', 'arguments: %d inputs are needed for %s', n, name);
    end
    % a choice is a name in text
    for i = 1:2:numel(choices)
        k = find(strcmp(names, choices{i}));
        v = args{k};
        if ischar(v)
            map = choices{i + 1};
            j = find(strcmp(map(1:2:end), v));
            if isempty(j)
                error('ricemath:geotech:out_of_range', '%s: unknown name ''%s'' (use %s)', choices{i}, v, strjoin(map(1:2:end), ', '));
            end
            args{k} = map{2 * j};
        elseif islogical(v)
            args{k} = double(v);
        end
    end
    if table_option
        args{n + 1} = calibration;
    end
    if uses_settings && isempty(settings)
        settings = ricemath.geotech.settings();
    end
    measured = cellfun(@isstruct, args);
    if nargout <= 1 && ~any(measured) && isempty(corr)
        varargout{1} = ricemath_geotech_mex('record', name, settings, args{:});
        return
    end
    if ~info(3) && ~info(4)
        error('ricemath:geotech:unavailable', '%s: this function has no uncertain form', name);
    end
    if any(measured(n_meas + 1:end))
        error('ricemath:geotech:bad_std_dev', '%s: only the first %d inputs can be measured', name, n_meas);
    end
    ext = cell(1, numel(extra));
    for i = 1:numel(extra)
        ext{i} = args{find(strcmp(names, extra{i}))};
    end
    vals = cell(1, n_meas);
    sds = cell(1, n_meas);
    for i = 1:n_meas
        if isstruct(args{i})
            vals{i} = args{i}.value;
            sds{i} = args{i}.std_dev;
        else
            vals{i} = args{i};
            sds{i} = 0;
        end
    end
    if ~isempty(corr)
        v = zeros(n_meas, 1);
        s = zeros(n_meas, 1);
        for i = 1:n_meas
            if numel(vals{i}) ~= 1
                error('ricemath:geotech:length', 'arguments: the correlation form takes single numbers');
            end
            v(i) = vals{i};
            s(i) = sds{i}(1);
        end
        [value, sd, wk, wi, grad] = ricemath_geotech_mex('propagate', name, settings, v, s, corr, ext{:});
        tail_items = {'gradient', grad};
    else
        pairs = [vals; sds];
        [value, sd, wk, wi] = ricemath_geotech_mex('uncertain', name, settings, pairs{:}, ext{:});
        tail_items = {};
    end
    varargout{1} = value;
    if nargout > 1
        kinds = {'', 'near_limit', 'outside_calibration'};
        varargout{2} = struct('std_dev', sd, 'warning', kinds{max(wk(:)) + 1}, 'warning_input', wi, tail_items{:});
    end
end
