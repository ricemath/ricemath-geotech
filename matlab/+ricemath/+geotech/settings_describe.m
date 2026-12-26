function rows = settings_describe(s)
% SETTINGS_DESCRIBE  Say which numbers are in use: key, value, std_dev, unit, citation, locator, text.
%   rows = ricemath.geotech.settings_describe(s)   gives a struct array.
%   ricemath.geotech.settings_describe(s)          prints the rows.
    if nargin < 1
        s = ricemath.geotech.settings();
    end
    info = ricemath_geotech_mex('settings_info');
    rows = struct('key', {}, 'value', {}, 'std_dev', {}, 'unit', {}, 'citation', {}, 'locator', {}, 'text', {});
    for i = 1:size(info, 1)
        try
            [v, sd] = ricemath_geotech_mex('settings_get', s, info{i, 1});
        catch
            v = NaN;
            sd = NaN;
        end
        rows(end + 1) = struct('key', info{i, 1}, 'value', v, 'std_dev', sd, 'unit', info{i, 2}, ...
            'citation', info{i, 3}, 'locator', info{i, 4}, 'text', info{i, 5}); %#ok<AGROW>
    end
    if nargout == 0
        for i = 1:numel(rows)
            fprintf('%s = %.17g +- %.17g [%s]\n    source: %s\n', rows(i).key, rows(i).value, ...
                rows(i).std_dev, rows(i).unit, rows(i).citation);
        end
        clear rows
    end
end
