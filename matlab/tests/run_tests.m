function failures = run_tests()
    % RUN_TESTS  Run the %!test blocks of every test_*.m file next to this file.
    %   FAILURES = run_tests() returns the number of failed blocks; 0 means all passed.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    files = dir(fullfile(fileparts(which('run_tests')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, base] = fileparts(files(k).name);
        [passed, total] = test(base, 'quiet');
        printf('%s: %d of %d passed\n', base, passed, total);
        failures = failures + (total - passed);
    end
end
