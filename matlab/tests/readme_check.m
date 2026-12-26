% Run the example of matlab/README.md and compare its output with the page.
% Usage: octave-cli --no-gui matlab/tests/readme_check.m <folder of the MEX file>
args = argv();
here = fileparts(mfilename('fullpath'));
root = fileparts(fileparts(here));
addpath(args{1});
addpath(fullfile(root, 'matlab'));
page = fileread(fullfile(root, 'matlab', 'README.md'));
assert(~isempty(strfind(page, '<!-- user-page -->')), 'the page has no user-page mark');
tok = regexp(page, '<!-- example -->\n```matlab\n(.*?)```\n\nOutput:\n\n```output\n(.*?)```', 'tokens', 'once');
assert(~isempty(tok), 'no example with its output in the page');
got = evalc(tok{1});
assert(strcmp(strtrim(got), strtrim(tok{2})), sprintf('the output differs:\n%s\n--- page:\n%s', got, tok{2}));
% The second example (slices and layers) gives the output of the page.
tok2 = regexp(page, '<!-- example-slices -->\n```matlab\n(.*?)```\n\nOutput:\n\n```output\n(.*?)```', 'tokens', 'once');
assert(~isempty(tok2), 'no example of slices with its output in the page');
assert(strcmp(strtrim(evalc(tok2{1})), strtrim(tok2{2})), 'the output of the slices example differs');
% The example file has the same lines as the page.
assert(strcmp(strtrim(fileread(fullfile(here, 'example.m'))(index(fileread(fullfile(here, 'example.m')), "\n") + 1:end)), strtrim(tok{1})), 'tests/example.m differs from the page');
% Each function of the package is named in the page.
files = dir(fullfile(root, 'matlab', '+ricemath', '+geotech', '*.m'));
for i = 1:numel(files)
    name = files(i).name(1:end - 2);
    if any(strcmp(name, {'dispatch', 'record'}))
        continue
    end
    assert(~isempty(strfind(page, ['`' name '`'])) || ~isempty(strfind(page, ['geotech.' name '('])), ['not in the page: ' name]);
end
fprintf('matlab page checked\n');
