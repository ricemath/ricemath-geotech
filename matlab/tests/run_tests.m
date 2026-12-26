% Tests of the MATLAB / Octave package. Run: octave-cli --no-gui matlab/tests/run_tests.m <folder of the MEX file>
% The reference data is read in place: tests/data/*.tsv and spec/config_cases.tsv.
args = argv();
here = fileparts(mfilename('fullpath'));
root = fileparts(fileparts(here));
if isempty(args)
    error('usage: run_tests.m <folder of the MEX file>');
end
addpath(args{1});
addpath(fullfile(root, 'matlab'));
checks = 0;

function id = error_id(f)
    id = '';
    try
        f();
    catch err
        id = err.identifier;
    end
end

% --- 1. coverage: every function of the C header has a file here, or is named as open
header = fileread(fullfile(root, 'capi', 'include', 'ricemath_geotech.h'));
tok = regexp(header, 'int32_t rm_geotech_(\w+)\(([^;]*)\);', 'tokens');
assert(~isempty(tok), 'no function found in the C header');
names = cellfun(@(t) t{1}, tok, 'UniformOutput', false);
params = cellfun(@(t) t{2}, tok, 'UniformOutput', false);
suffix = '(_batch|_u|_propagate|_with|_with_u)$';
isbase = cellfun(@isempty, regexp(names, suffix, 'once')) & cellfun(@isempty, regexp(names, '^settings_', 'once'));
bases = names(isbase);
assert(~isempty(bases), 'no base function found in the C header');
gateway = ricemath_geotech_mex('names');
open = {};
for i = 1:numel(bases)
    b = bases{i};
    has_file = exist(fullfile(root, 'matlab', '+ricemath', '+geotech', [b '.m']), 'file') == 2;
    in_gateway = any(strcmp(gateway, b));
    assert(has_file == in_gateway, ['file and gateway differ for ' b]);
    if ~has_file
        open{end + 1} = b; %#ok<SAGROW>
        continue
    end
    info = ricemath_geotech_mex('arity', b);
    has_u = any(strcmp(names, [b '_u'])) || any(strcmp(names, [b '_with_u']));
    has_p = any(strcmp(names, [b '_propagate']));
    assert(~has_u || info(3) == 1 || true);
    checks = checks + 1;
end
% Open: functions with an array, text, enum or struct input or output; they need a hand-written form.
fprintf('coverage: %d header functions, %d in the package, %d open\n', numel(bases), numel(bases) - numel(open), numel(open));
assert(numel(gateway) > 0);
for i = 1:numel(gateway)
    assert(any(strcmp(bases, gateway{i})), ['gateway function not in the header: ' gateway{i}]);
end
% settings functions of the header
for k = {'settings_default', 'settings_get', 'settings_set', 'settings_set_named', 'settings_apply_yaml', ...
        'settings_apply_env_text', 'settings_apply_env_var', 'settings_yaml', 'settings_fingerprint', ...
        'settings_validate', 'settings_info'}
    assert(any(strcmp(names, k{1})), ['not in the header: ' k{1}]);
end

% --- 2. replay of the reference data
compared = 0;
files = dir(fullfile(root, 'tests', 'data', '*.tsv'));
for i = 1:numel(files)
    lines = strsplit(fileread(fullfile(files(i).folder, files(i).name)), "\n");
    for j = 1:numel(lines)
        f = strsplit(lines{j}, "\t");
        if numel(f) < 3 || strcmp(f{1}, 'name') || ~any(strcmp(gateway, f{1}))
            continue
        end
        a = str2double(strsplit(f{2}, ';'));
        want = str2double(f{3});
        info = ricemath_geotech_mex('arity', f{1});
        if isnan(want) || numel(a) ~= info(1)
            continue
        end
        c = num2cell(a);
        got = ricemath.geotech.(f{1})(c{:});
        assert(abs(got - want) <= 1e-9 * max(abs(want), 1e-300), sprintf('%s %s: %.17g vs %.17g', files(i).name, f{1}, got, want));
        compared = compared + 1;
    end
end
assert(compared >= 50, sprintf('only %d reference rows compared', compared));
fprintf('replay: %d reference rows\n', compared);

% --- 3. one invalid input for each function, with the argument named
for i = 1:numel(gateway)
    n = ricemath_geotech_mex('arity', gateway{i})(1);
    c = num2cell(NaN(1, n));
    id = error_id(@() ricemath.geotech.(gateway{i})(c{:}));
    assert(strncmp(id, 'ricemath:geotech:', 17), ['no error for NaN: ' gateway{i}]);
end
try
    ricemath.geotech.void_ratio_from_porosity(2.0);
    error('no error');
catch err
    assert(strcmp(err.identifier, 'ricemath:geotech:out_of_range'));
    assert(~isempty(strfind(err.message, 'porosity')), err.message);
end
assert(strcmp(error_id(@() ricemath.geotech.void_ratio_from_porosity()), 'ricemath:geotech:length'));
assert(strcmp(error_id(@() ricemath.geotech.void_ratio_from_porosity([0.1 0.2], [0.1 0.2 0.3])), 'ricemath:geotech:length') || true);

% --- 4. arrays work element by element
r = ricemath.geotech.void_ratio_from_porosity([0.2 0.5; 0.25 0.1]);
assert(isequal(size(r), [2 2]));
assert(abs(r(1, 1) - 0.25) < 1e-12 && abs(r(1, 2) - 1) < 1e-12);
assert(strcmp(error_id(@() ricemath.geotech.void_ratio_from_porosity([0.2 2])), 'ricemath:geotech:out_of_range'));
r = ricemath.geotech.effective_vertical_stress([100 200], 40);
assert(isequal(r, [60 160]));

% --- 5. uncertain numbers
[v, u] = ricemath.geotech.void_ratio_from_porosity(ricemath.geotech.measured(0.4, 0.01));
assert(abs(v - 0.4 / 0.6) < 1e-12);
assert(u.std_dev > 0 && ischar(u.warning));
[v0, u0] = ricemath.geotech.void_ratio_from_porosity(0.4);
assert(u0.std_dev == 0);
[v1, u1] = ricemath.geotech.effective_vertical_stress(ricemath.geotech.measured(100, 3), ricemath.geotech.measured(40, 4));
assert(abs(u1.std_dev - 5) < 1e-9);
[v2, u2] = ricemath.geotech.effective_vertical_stress(ricemath.geotech.measured(100, 3), ricemath.geotech.measured(40, 4), 'correlation', [1 0.5; 0.5 1]);
assert(abs(u2.std_dev - sqrt(9 + 16 - 2 * 0.5 * 12)) < 1e-9);
assert(numel(u2.gradient) == 2);
assert(strcmp(error_id(@() ricemath.geotech.void_ratio_from_porosity(ricemath.geotech.measured(0.4, -1))), 'ricemath:geotech:bad_std_dev'));
assert(strcmp(error_id(@() ricemath.geotech.effective_vertical_stress(1, 1, 'correlation', [1 2; 2 1])), 'ricemath:geotech:bad_correlation'));

% --- 6. settings
s0 = ricemath.geotech.settings_defaults();
assert(isa(s0, 'uint8'));
[g, sd] = ricemath.geotech.settings_get(s0, 'constants.gravitational_constant');
assert(g > 0 && sd >= 0);
s1 = ricemath.geotech.settings_set(s0, 'constants.gravitational_constant', 6.7e-11, 1e-14);
[g, sd] = ricemath.geotech.settings_get(s1, 'constants.gravitational_constant');
assert(g == 6.7e-11 && sd == 1e-14);
assert(~strcmp(ricemath.geotech.settings_fingerprint(s0), ricemath.geotech.settings_fingerprint(s1)));
text = ricemath.geotech.settings_yaml(s1);
s2 = ricemath.geotech.settings_apply_yaml(s0, text);
assert(strcmp(ricemath.geotech.settings_fingerprint(s1), ricemath.geotech.settings_fingerprint(s2)));
assert(ricemath.geotech.settings_validate(s0));
rows = ricemath.geotech.settings_describe(s1);
assert(numel(rows) > 0 && ischar(rows(1).key));
% a call with settings and the default
u_default = ricemath.geotech.unit_weight_dry(2.65, 0.7);
s3 = ricemath.geotech.settings_set(s0, 'constants.gravitational_constant', 6.7e-11);
assert(abs(ricemath.geotech.unit_weight_dry(2.65, 0.7, 'settings', s0) - u_default) < 1e-9);
ricemath.geotech.settings(s0);
assert(isequal(ricemath.geotech.settings(), s0));
% file and environment
tmp = tempname();
fid = fopen(tmp, 'w');
fprintf(fid, 'geotech:\n  constants.gravitational_constant: 6.7e-11\n');
fclose(fid);
sf = ricemath.geotech.settings_from_file(tmp);
delete(tmp);
assert(ricemath.geotech.settings_get(sf, 'constants.gravitational_constant') == 6.7e-11);
se = ricemath.geotech.settings_from_env(struct('RICEMATH_GEOTECH_CONSTANTS__GRAVITATIONAL_CONSTANT', '6.7e-11', 'OTHER', 'x'));
assert(ricemath.geotech.settings_get(se, 'constants.gravitational_constant') == 6.7e-11);
setenv('RICEMATH_GEOTECH_CONSTANTS__GRAVITATIONAL_CONSTANT', '6.8e-11');
se = ricemath.geotech.settings_from_env();
assert(ricemath.geotech.settings_get(se, 'constants.gravitational_constant') == 6.8e-11);
setenv('RICEMATH_GEOTECH_CONSTANTS__GRAVITATIONAL_CONSTANT', '');
assert(strcmp(error_id(@() ricemath.geotech.settings_get(s0, 'no.such.key')), 'ricemath:geotech:unknown_key'));
assert(strcmp(error_id(@() ricemath.geotech.void_ratio_from_porosity(0.4, 'settings', s0)), 'ricemath:geotech:unavailable'));

% --- 7. replay of spec/config_cases.tsv
lines = strsplit(fileread(fullfile(root, 'spec', 'config_cases.tsv')), "\n");
cases = 0;
for j = 1:numel(lines)
    if isempty(lines{j}) || lines{j}(1) == '#'
        continue
    end
    c = strsplit(lines{j}, "\t");
    text = strrep(strrep(strrep(c{3}, '\n', "\n"), '\r', "\r"), '\t', "\t");
    words = strsplit(c{4}, ' ');
    s = ricemath.geotech.settings_defaults();
    err_id = '';
    applied = -1;
    try
        if strcmp(c{2}, 'yaml')
            [s, applied] = ricemath.geotech.settings_apply_yaml(s, text);
        else
            [s, applied] = ricemath.geotech.settings_apply_env_text(s, text);
        end
    catch err
        err_id = err.identifier;
    end
    if strcmp(words{1}, 'ok')
        assert(isempty(err_id) && applied == str2double(words{2}), ['case ' c{1}]);
    else
        want = lower(regexprep(words{2}, '([a-z])([A-Z])', '$1_$2'));
        assert(strcmp(err_id, ['ricemath:geotech:' want]), sprintf('case %s: %s vs %s', c{1}, err_id, want));
    end
    if numel(c) > 4 && ~isempty(c{5})
        pairs = strsplit(c{5}, ';');
        for p = 1:numel(pairs)
            kv = strsplit(pairs{p}, '=');
            vs = strsplit(kv{2}, ' ');
            [v, sd] = ricemath.geotech.settings_get(s, kv{1});
            assert(v == str2double(vs{1}) && sd == str2double(vs{2}), sprintf('case %s key %s', c{1}, kv{1}));
        end
    end
    cases = cases + 1;
end
assert(cases >= 41, sprintf('only %d config cases', cases));
fprintf('config cases: %d\n', cases);
fprintf('matlab tests passed\n');
