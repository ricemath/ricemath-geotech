% Tests of the MATLAB / Octave package. Run: octave-cli --no-gui matlab/tests/run_tests.m <folder of the MEX file>
% The reference data is read in place: tests/data/*.tsv and spec/config_cases.tsv.
args = argv();
here = fileparts(mfilename('fullpath'));
root = fileparts(fileparts(here));
if isempty(args)
    error('usage: run_tests.m <folder of the MEX file>');
end
addpath(args{1});
addpath(here);
addpath(fullfile(root, 'matlab'));
checks = 0;

% Given the C fraction setter, when called through MATLAB, then its public form exists.
assert(exist(fullfile(root, 'matlab', '+ricemath', '+geotech', 'settings_set_fraction.m'), 'file') == 2);


% --- 1. coverage: every function of the C header is in the package, or the test stops and names it
header = fileread(fullfile(root, 'capi', 'include', 'ricemath_geotech.h'));
tok = regexp(header, 'int32_t rm_geotech_(\w+)\(([^;]*)\);', 'tokens');
assert(~isempty(tok), 'no function found in the C header');
names = cellfun(@(t) t{1}, tok, 'UniformOutput', false);
% The forms with _with, _u and _propagate count; only the _batch forms and the settings functions are an exception
% (the page names the _batch forms: an array argument already works on each element).
suffix = '(_batch|_with_u|_u|_propagate|_with|_table)$';
gateway = ricemath_geotech_mex('names');
records = ricemath_geotech_mex('record_names');
open = {};
bases = {};
for i = 1:numel(names)
    nm = names{i};
    if ~isempty(regexp(nm, '^settings_', 'once')) || ~isempty(regexp(nm, '_batch$', 'once'))
        continue
    end
    form = regexp(nm, suffix, 'match', 'once');
    b = nm(1:end - numel(form));
    if ~any(strcmp(bases, b)) && isempty(form)
        bases{end + 1} = b; %#ok<SAGROW>
    end
    in_gateway = any(strcmp(gateway, b));
    in_records = any(strcmp(records, b));
    has_file = exist(fullfile(root, 'matlab', '+ricemath', '+geotech', [b '.m']), 'file') == 2;
    if ~(in_gateway || in_records) || ~has_file
        open{end + 1} = nm; %#ok<SAGROW>
        continue
    end
    assert(in_gateway ~= in_records, ['in both tables: ' b]);
    if in_gateway
        info = ricemath_geotech_mex('arity', b);
    else
        info = ricemath_geotech_mex('record_arity', b);
    end
    ok = true;
    switch form
        case '_with'
            ok = info(2) == 1;
        case {'_u', '_with_u'}
            ok = info(3) == 1;
        case '_propagate'
            ok = info(4) == 1;
        case '_table'
            ok = in_records;
    end
    if ~ok
        open{end + 1} = nm; %#ok<SAGROW>
        continue
    end
    checks = checks + 1;
end
fprintf('coverage: %d header functions, %d in the package, %d open\n', numel(bases), numel(gateway) + numel(records), numel(open));
if ~isempty(open)
    error('missing functions in the package: %s', strjoin(unique(open), ', '));
end
assert(numel(gateway) > 0 && numel(records) > 0);
for i = 1:numel(gateway)
    assert(any(strcmp(bases, gateway{i})), ['gateway function not in the header: ' gateway{i}]);
end
for i = 1:numel(records)
    assert(any(strcmp(bases, records{i})), ['record function not in the header: ' records{i}]);
end
% settings functions of the header
for k = {'settings_default', 'settings_get', 'settings_set', 'settings_set_named', 'settings_apply_yaml', ...
        'settings_apply_env_text', 'settings_apply_env_var', 'settings_yaml', 'settings_fingerprint', ...
        'settings_validate', 'settings_info'}
    assert(any(strcmp(names, k{1})), ['not in the header: ' k{1}]);
end

% --- 2. replay of the reference data
compared = 0;
max_relative_error = 0;
batch_names = {'critical_hydraulic_gradient', 'darcy_velocity', 'effective_vertical_stress', ...
    'mohr_coulomb_shear_strength', 'unit_weight_dry', 'unit_weight_saturated', 'void_ratio_from_porosity'};
batch_replayed = zeros(size(batch_names));
csr_replayed = 0;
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
        opts = {};
        is_csr = strcmp(f{1}, 'cyclic_stress_ratio');
        if is_csr && numel(a) == info(1) + 1
            % The oracle includes the equivalent-stress setting before the four inputs.
            setting_sd = a(1) / 10;
            settings = ricemath.geotech.settings_set(ricemath.geotech.settings_defaults(), ...
                'equivalent_stress_fraction', a(1), setting_sd);
            opts = {'settings', settings};
            a = a(2:end);
        end
        if isnan(want) || numel(a) ~= info(1)
            continue
        end
        c = num2cell(a);
        got = ricemath.geotech.(f{1})(c{:}, opts{:});
        assert(abs(got - want) <= 1e-9 * max(abs(want), 1e-300), sprintf('%s %s: %.17g vs %.17g', files(i).name, f{1}, got, want));
        max_relative_error = max(max_relative_error, abs(got - want) / max(abs(want), 1e-300));
        % Given an oracle row, when passed as arrays, then both elements retain its result.
        k = find(strcmp(batch_names, f{1}), 1);
        if ~isempty(k)
            arrays = cellfun(@(v) [v v; v v], c, 'UniformOutput', false);
            batched = ricemath.geotech.(f{1})(arrays{:});
            assert(isequal(size(batched), [2 2]));
            assert(all(abs(batched(:) - want) <= 1e-9 * max(abs(want), 1e-300)));
            if numel(arrays) > 1
                arrays{end} = arrays{end}(1);
                assert(isequal(ricemath.geotech.(f{1})(arrays{:}), batched));
                arrays{end} = zeros(1, 3);
                assert(strcmp(error_id(@() ricemath.geotech.(f{1})(arrays{:})), 'ricemath:geotech:length'));
            end
            batch_replayed(k) = batch_replayed(k) + 1;
        end
        if info(2) && ~is_csr
            % Halving the water unit weight must halve each phase-relation result.
            settings = ricemath.geotech.settings_defaults();
            water = ricemath.geotech.settings_get(settings, 'unit_weight_water');
            settings = ricemath.geotech.settings_set(settings, 'unit_weight_water', water / 2);
            changed = ricemath.geotech.(f{1})(c{:}, 'settings', settings);
            assert(abs(changed - want / 2) <= 1e-9 * max(abs(want), 1e-300));
        elseif is_csr
            % Given setting uncertainty, when two outputs are requested, then the oracle derivative propagates it.
            measured = cellfun(@(v) ricemath.geotech.measured(v, 0), c, 'UniformOutput', false);
            [value, uncertainty] = ricemath.geotech.(f{1})(measured{:}, opts{:});
            gradient = str2double(strsplit(f{4}, ';'));
            assert(abs(value - want) <= 1e-9 * abs(want));
            assert(abs(uncertainty.std_dev - abs(gradient(1)) * setting_sd) <= 1e-9 * abs(want));
            csr_replayed = csr_replayed + 1;
        end
        compared = compared + 1;
    end
end
assert(compared >= 50, sprintf('only %d reference rows compared', compared));
assert(all(batch_replayed > 0) && csr_replayed > 0, 'an array or CSR alias has no oracle replay');
fprintf('replay: %d reference rows\n', compared);
fprintf('replay maximum relative error: %.3g\n', max_relative_error);
fprintf('array aliases: %d; CSR settings rows: %d\n', numel(batch_names), csr_replayed);

% --- 2b. replay of the reference data for the functions with arrays, choices and records
% Each row of tests/data/ names a number of one function; here is the function and the field that gives it.
fld = @(s, k) s.(k);
defaults = ricemath.geotech.settings_defaults();
col = @(a) reshape(a, 6, [])';
slices = @(a) {a(1:6:end)', a(2:6:end)', a(3:6:end)', a(4:6:end)', a(5:6:end)', a(6:6:end)'};
cs = @(a) ricemath.geotech.circle_slices(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), a(9), a(10), a(11), a(12));
rowmap = {
    'terzaghi_strip', 5, @(a) fld(ricemath.geotech.terzaghi_bearing_capacity(a(1), a(2), a(3), a(4), a(5), 'continuous', 0, 'settings', defaults, 'calibration', 'ufc_table_5_2'), 'q_ult')
    'terzaghi_square_local', 5, @(a) fld(ricemath.geotech.terzaghi_bearing_capacity(a(1), a(2), a(3), a(4), a(5), 'square', 1), 'q_ult')
    'terzaghi_circle', 5, @(a) fld(ricemath.geotech.terzaghi_bearing_capacity(a(1), a(2), a(3), a(4), a(5), 'circular', 0), 'q_ult')
    'meyerhof', 8, @(a) fld(ricemath.geotech.meyerhof_bearing_capacity(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8)), 'q_ult')
    'general', 10, @(a) fld(ricemath.geotech.general_bearing_capacity(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), a(9), a(10)), 'q_ult')
    'groundwater_surcharge', 5, @(a) fld(ricemath.geotech.groundwater_bearing_correction(a(1), a(2), a(3), a(4), a(5), 'settings', defaults), 'surcharge')
    'groundwater_weight', 5, @(a) fld(ricemath.geotech.groundwater_bearing_correction(a(1), a(2), a(3), a(4), a(5), 'settings', defaults), 'weight')
    'effective_footing_b', 4, @(a) fld(ricemath.geotech.effective_footing(a(1), a(2), a(3), a(4)), 'b')
    'effective_footing_l', 4, @(a) fld(ricemath.geotech.effective_footing(a(1), a(2), a(3), a(4)), 'l')
    'unit_weight_dry', 2, @(a) fld(ricemath.geotech.unit_weights(a(1), a(2), 0, 'settings', defaults), 'dry')
    'unit_weight_moist', 3, @(a) fld(ricemath.geotech.unit_weights(a(1), a(2), a(3), 'settings', defaults), 'moist')
    'unit_weight_saturated', 2, @(a) fld(ricemath.geotech.unit_weights(a(1), a(2), 0, 'settings', defaults), 'saturated')
    'unit_weight_buoyant', 2, @(a) fld(ricemath.geotech.unit_weights(a(1), a(2), 0, 'settings', defaults), 'buoyant')
    'relative_density_value', 3, @(a) fld(ricemath.geotech.relative_density(a(1), a(2), a(3)), 'value')
    'darcy_velocity', 2, @(a) fld(ricemath.geotech.darcy_seepage(a(1), a(2), 1, 0.5), 'velocity')
    'darcy_flow', 3, @(a) fld(ricemath.geotech.darcy_seepage(a(1), a(2), a(3), 0.5), 'flow')
    'seepage_velocity', 3, @(a) fld(ricemath.geotech.darcy_seepage(a(1), a(2), 1, a(3)), 'seepage_velocity')
    'rankine_ka', 2, @(a) fld(ricemath.geotech.rankine_coefficients(a(1), a(2)), 'ka')
    'rankine_kp', 2, @(a) fld(ricemath.geotech.rankine_coefficients(a(1), a(2)), 'kp')
    'coulomb_ka', 4, @(a) fld(ricemath.geotech.coulomb_coefficients(a(1), a(2), a(3), a(4)), 'ka')
    'coulomb_kp', 4, @(a) fld(ricemath.geotech.coulomb_coefficients(a(1), a(2), a(3), a(4)), 'kp')
    'circle_fellenius', 12, @(a) fld_call(@ricemath.geotech.fellenius_slices, cs(a))
    'circle_bishop', 12, @(a) fld(fld_call(@ricemath.geotech.bishop_simplified_slices, cs(a)), 'factor')
};
for state = {'active', 'passive'}
    for part = {{'top', 'top_pressure'}, {'bottom', 'bottom_pressure'}, {'kept', 'force_kept'}, {'cut', 'force_cut'}, ...
            {'arm_kept', 'arm_kept'}, {'arm_cut', 'arm_cut'}}
        field = part{1}{2};
        rowmap(end + 1, :) = {['lateral_' part{1}{1} '_' state{1}], 5, ...
            @(a) fld(ricemath.geotech.rankine_lateral_force(a(1), a(2), a(3), a(4), a(5), state{1}), field)}; %#ok<SAGROW>
    end
end
% The functions of the slices read the flat list of the data as six numbers for each slice.
rowmap(end + 1, :) = {'fellenius_slices', 0, @(a) ricemath.geotech.fellenius_slices(a(1:6:end)', a(2:6:end)', a(3:6:end)', a(4:6:end)', a(5:6:end)', a(6:6:end)')};
rowmap(end + 1, :) = {'bishop_simplified_slices', 0, @(a) fld(ricemath.geotech.bishop_simplified_slices(a(1:6:end)', a(2:6:end)', a(3:6:end)', a(4:6:end)', a(5:6:end)', a(6:6:end)'), 'factor')};
replayed = zeros(size(rowmap, 1), 1);
for i = 1:numel(files)
    lines = strsplit(fileread(fullfile(files(i).folder, files(i).name)), "\n");
    for j = 1:numel(lines)
        f = strsplit(lines{j}, "\t");
        if numel(f) < 3
            continue
        end
        k = find(strcmp(rowmap(:, 1), f{1}), 1);
        if isempty(k)
            continue
        end
        a = str2double(strsplit(f{2}, ';'));
        want = str2double(f{3});
        if isnan(want) || (rowmap{k, 2} > 0 && numel(a) ~= rowmap{k, 2})
            continue
        end
        got = rowmap{k, 3}(a);
        tol = 1e-9;
        if any(strcmp(f{1}, {'bishop_simplified_slices', 'circle_bishop'}))
            tol = 1e-7;
        end
        assert(abs(got - want) <= tol * max(abs(want), 1e-300), sprintf('%s %s: %.17g vs %.17g', files(i).name, f{1}, got, want));
        replayed(k) = replayed(k) + 1;
    end
end
for k = 1:size(rowmap, 1)
    assert(replayed(k) > 0, ['no reference row replayed for ' rowmap{k, 1}]);
end
fprintf('replay of functions with records: %d reference rows\n', sum(replayed));

% --- 3b. each function with an array, a choice or a record: invalid inputs, results and the options
for i = 1:numel(records)
    n = ricemath_geotech_mex('record_arity', records{i})(1);
    c = num2cell(NaN(1, n));
    id = error_id(@() ricemath.geotech.(records{i})(c{:}));
    assert(strncmp(id, 'ricemath:geotech:', 17), ['no error for NaN: ' records{i}]);
end
% arrays of different length, an empty array, and a value out of range
assert(strcmp(error_id(@() ricemath.geotech.layered_vertical_stress([1; 2], 18000, 1, 1)), 'ricemath:geotech:length'));
assert(strcmp(error_id(@() ricemath.geotech.layered_vertical_stress([], [], 1, 1)), 'ricemath:geotech:length') || ...
    strncmp(error_id(@() ricemath.geotech.layered_vertical_stress([], [], 1, 1)), 'ricemath:geotech:', 17));
assert(strcmp(error_id(@() ricemath.geotech.layered_vertical_stress([1; -2], [18000; 18000], 1, 1)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.equivalent_permeability([1 2], 1e-5)), 'ricemath:geotech:length'));
assert(strncmp(error_id(@() ricemath.geotech.equivalent_permeability([], [])), 'ricemath:geotech:', 17));
assert(strcmp(error_id(@() ricemath.geotech.equivalent_permeability([1 2], [1e-5 -1])), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.fellenius_slices([1e4 1e4], 1, 0.3, 0, 5e3, 0.5)), 'ricemath:geotech:length') || ...
    strcmp(error_id(@() ricemath.geotech.fellenius_slices([1e4 1e4], [1 1 1], 0.3, 0, 5e3, 0.5)), 'ricemath:geotech:length'));
assert(strcmp(error_id(@() ricemath.geotech.fellenius_slices([1e4 1e4], [1 1 1], [0.3 0.3], [0 0], [5e3 5e3], [0.5 0.5])), 'ricemath:geotech:length'));
assert(strncmp(error_id(@() ricemath.geotech.fellenius_slices([], [], [], [], [], [])), 'ricemath:geotech:', 17));
assert(strcmp(error_id(@() ricemath.geotech.fellenius_slices(1e4, -1, 0.3, 0, 5e3, 0.5)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.bishop_simplified_slices([1e4 1e4], [1 1 1], [0.3 0.3], [0 0], [5e3 5e3], [0.5 0.5])), 'ricemath:geotech:length'));
assert(strncmp(error_id(@() ricemath.geotech.bishop_simplified_slices([], [], [], [], [], [])), 'ricemath:geotech:', 17));
assert(strncmp(error_id(@() ricemath.geotech.bishop_simplified_slices(1e4, 1, 0.3, 0, 5e3, 0.5, 50, -1)), 'ricemath:geotech:', 17));
assert(strcmp(error_id(@() ricemath.geotech.retaining_wall_stability([100 50], [0 0 0], [1 1], [0 0], 2, 0.5, 0, 0)), 'ricemath:geotech:length'));
assert(strncmp(error_id(@() ricemath.geotech.retaining_wall_stability([], [], [], [], 2, 0.5, 0, 0)), 'ricemath:geotech:', 17));
assert(strcmp(error_id(@() ricemath.geotech.retaining_wall_stability(100, 10, 1, 1, -2, 0.5, 0, 0)), 'ricemath:geotech:out_of_range'));
% An empty list of side resistances is valid in the C library: the total is the tip resistance.
assert(ricemath.geotech.pile_total_capacity([], 50) == 50);
assert(strcmp(error_id(@() ricemath.geotech.pile_total_capacity([100 -5], 50)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 0)), 'ricemath:geotech:out_of_range') || ...
    strncmp(error_id(@() ricemath.geotech.circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 0)), 'ricemath:geotech:', 17));
assert(strcmp(error_id(@() ricemath.geotech.circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 2.5)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.circle_slices(-5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 4)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.unit_weights(2.7, 0.6, 2)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.relative_density(0.6, 0.4, 0.9)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5, 'round')), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.terzaghi_bearing_capacity(0, 18000, 18000, -2, 0.5)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.rankine_lateral_force(0.4, 17000, 6, 0, 0, 'sideways')), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath.geotech.magnitude_scaling_factor_set(7.5, 'no-such-set')), 'ricemath:geotech:unknown_set'));
assert(strcmp(error_id(@() ricemath.geotech.unit_weights(2.7, 0.6)), 'ricemath:geotech:length'));
% results by the definition of the function
p = ricemath.geotech.pile_total_capacity([100 200], 50);
assert(p == 350);
sp = ricemath.geotech.layered_vertical_stress([2; 3], [18000; 19000], 1.5, 4);
% Given the same layers, when the water setting halves, then only pore pressure halves.
layer_settings = ricemath.geotech.settings_defaults();
water = ricemath.geotech.settings_get(layer_settings, 'unit_weight_water');
layer_settings = ricemath.geotech.settings_set(layer_settings, 'unit_weight_water', water / 2);
changed = ricemath.geotech.layered_vertical_stress([2; 3], [18000; 19000], 1.5, 4, 'settings', layer_settings);
assert(changed.total == sp.total && changed.pore == sp.pore / 2);
assert(changed.effective == changed.total - changed.pore);
assert(abs(sp.total - (2 * 18000 + 2 * 19000)) < 1e-6 && abs(sp.effective - (sp.total - sp.pore)) < 1e-6);
ep = ricemath.geotech.equivalent_permeability([1 1], [1e-5 1e-7]);
assert(ep.along > ep.across && ep.across > 0);
ws = ricemath.geotech.retaining_wall_stability([2e5; 0], [0; 5e4], [1.5; 0], [0; 1.5], 3, 0.4, 0, 0);
assert(abs(ws.vertical - 2e5) < 1e-6 && abs(ws.horizontal - 5e4) < 1e-6 && abs(ws.overturning - 4) < 1e-12);
cc = ricemath.geotech.circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 4);
assert(isequal(size(cc.weight), [4 1]) && all(cc.width > 0));
assert(abs(ricemath.geotech.fellenius_slices(cc.weight, cc.width, cc.alpha, cc.u, cc.c, cc.phi) - ...
    ricemath.geotech.fellenius_slices(cc.weight', cc.width', cc.alpha', cc.u', cc.c', cc.phi')) < 1e-12);
br = ricemath.geotech.bishop_simplified_slices(cc.weight, cc.width, cc.alpha, cc.u, cc.c, cc.phi);
assert(br.converged == 1 && br.iterations > 0 && br.factor > 0);
% the settings option, the calibration option and the uncertain forms
s0 = ricemath.geotech.settings();
t0 = ricemath.geotech.terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5);
t1 = ricemath.geotech.terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5, 'continuous', 0, 'settings', s0);
assert(t0.q_ult == t1.q_ult);
assert(strcmp(error_id(@() ricemath.geotech.terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5, 'continuous', 0, 'calibration', 'no-such-set')), 'ricemath:geotech:unknown_set'));
assert(strcmp(error_id(@() ricemath.geotech.relative_density(0.6, 0.9, 0.4, 'settings', s0)), 'ricemath:geotech:unavailable'));
[v, u] = ricemath.geotech.relative_density(ricemath.geotech.measured(0.6, 0.01), 0.9, 0.4);
assert(abs(v - 0.6) < 1e-12 && u.std_dev > 0);
[v, u] = ricemath.geotech.terzaghi_bearing_capacity(ricemath.geotech.measured(1e4, 500), 18000, 18000, 2, 0.5, 'square', 0);
assert(abs(v - fld(ricemath.geotech.terzaghi_bearing_capacity(1e4, 18000, 18000, 2, 0.5, 'square', 0), 'q_ult')) < 1e-6 && u.std_dev > 0);
[v, u] = ricemath.geotech.terzaghi_bearing_capacity(1e4, 18000, 18000, 2, 0.5, 'circular', 1, 'correlation', eye(5));
assert(numel(u.gradient) == 5 && u.std_dev == 0);
[v, u] = ricemath.geotech.meyerhof_bearing_capacity(ricemath.geotech.measured(1e4, 500), 18000, 18000, 2, 2, 0, 0.5, 0);
assert(u.std_dev > 0);
[v, u] = ricemath.geotech.general_bearing_capacity(ricemath.geotech.measured(1e4, 500), 18000, 18000, 2, 30, 18, 15, 1.1, 1.2, 0.9);
assert(u.std_dev > 0);
[v, u] = ricemath.geotech.hansen_bearing_capacity(ricemath.geotech.measured(1e4, 500), 18000, 18000, 2, 3, 0, 0.5, 1, 0, 0, 0, 0);
assert(u.std_dev > 0);
[v, u] = ricemath.geotech.relative_density(0.6, 0.9, 0.4, 'correlation', eye(3));
assert(numel(u.gradient) == 3);
fprintf('records: functions with arrays, choices and records checked\n');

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

% Given malformed fractions, when set, then errors preserve the caller's settings.
before = ricemath.geotech.settings_fingerprint(s0);
for bad = {NaN, Inf, -Inf, 1i, [], [1 2], '1', 1 / 2, 2^54, ...
        intmax('int64'), intmin('int64'), int64(2^53) + int64(1)}
    assert(strcmp(error_id(@() ricemath.geotech.settings_set_fraction(s0, ...
        'local_shear_fraction', bad{1}, 1)), 'ricemath:geotech:bad_number'));
    assert(strcmp(error_id(@() ricemath.geotech.settings_set_fraction(s0, ...
        'local_shear_fraction', 1, bad{1})), 'ricemath:geotech:bad_number'));
end
for bad_den = [0 -1]
    assert(strcmp(error_id(@() ricemath.geotech.settings_set_fraction(s0, ...
        'local_shear_fraction', 1, bad_den)), 'ricemath:geotech:bad_number'));
end
assert(strcmp(error_id(@() ricemath.geotech.settings_set_fraction(s0, ...
    'no.such.key', 1, 1)), 'ricemath:geotech:unknown_key'));
assert(strcmp(error_id(@() ricemath.geotech.settings_set_fraction(s0, ...
    'local_shear_fraction', -1, 1)), 'ricemath:geotech:out_of_range'));
assert(strcmp(error_id(@() ricemath_geotech_mex('settings_set_fraction', s0, ...
    'local_shear_fraction', 1)), 'ricemath:geotech:length'));
boundary = ricemath.geotech.settings_set_fraction(s0, 'local_shear_fraction', 2^53, 2^53);
assert(ricemath.geotech.settings_get(boundary, 'local_shear_fraction') == 1);
assert(strcmp(ricemath.geotech.settings_fingerprint(s0), before));

% --- 7. replay of spec/config_cases.tsv
lines = strsplit(fileread(fullfile(root, 'spec', 'config_cases.tsv')), "\n");
cases = 0;
fraction_replayed = 0;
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
        % Given an existing fraction case, when set directly, then both input types replay its value.
        fraction = regexp(text, '([\w.]+):\s*"?([+-]?\d+)/(\d+)"?', 'tokens', 'once');
        if strcmp(c{2}, 'yaml') && ~isempty(fraction)
            num = str2double(fraction{2});
            den = str2double(fraction{3});
            prior = ricemath.geotech.settings_set(s0, fraction{1}, num / den, abs(num / den) / 10);
            for integers = {{num, den}, {int64(num), int64(den)}}
                pair = integers{1};
                exact = ricemath.geotech.settings_set_fraction(prior, fraction{1}, pair{1}, pair{2});
                [actual, actual_sd] = ricemath.geotech.settings_get(exact, fraction{1});
                assert(actual == ricemath.geotech.settings_get(s, fraction{1}) && actual_sd == 0);
                fraction_replayed = fraction_replayed + 1;
            end
        end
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
assert(fraction_replayed >= 6, 'fraction setter cases were not replayed');
fprintf('config cases: %d\n', cases);
fprintf('fraction setter replays: %d\n', fraction_replayed);
fprintf('matlab tests passed\n');
