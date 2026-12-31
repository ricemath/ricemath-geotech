function id = error_id(f)
    id = '';
    try
        f();
    catch err
        id = err.identifier;
    end
end
