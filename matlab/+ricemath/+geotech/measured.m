function m = measured(value, std_dev)
% MEASURED  A number with its standard deviation, to give to a function of this package.
%   m = ricemath.geotech.measured(value, std_dev)
%   With two outputs the function then gives the uncertain result.
    if nargin < 2
        std_dev = 0;
    end
    m = struct('value', value, 'std_dev', std_dev);
end
