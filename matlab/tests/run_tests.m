function failures = run_tests()
    % RUN_TESTS  Run the %!test blocks of every test_*.m file; FAILURES is the failure count.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(which('run_tests')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        name = files(k).name;
        [passed, total] = test(name(1:(end - 2)), 'quiet');
        printf('%s: %d of %d passed\n', files(k).name, passed, total);
        failures = failures + (total - passed);
    end
end
