function s = settings_from_file(path, s)
% SETTINGS_FROM_FILE  The default settings, or s, with the section 'geotech' of a .yml file applied.
    if nargin < 2
        s = ricemath.geotech.settings_defaults();
    end
    fid = fopen(path, 'r');
    if fid < 0
        error('ricemath:geotech:bad_syntax', '%s: the file cannot be read', path);
    end
    text = fread(fid, Inf, 'uint8=>char')';
    fclose(fid);
    s = ricemath.geotech.settings_apply_yaml(s, text);
end
