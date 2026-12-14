function test_docs()
    % TEST_DOCS  The document docs/matlab.md matches the example script and its output.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the document, when the example runs, then its output equals the text block.
%! here = fileparts(which('test_docs'));
%! root = fullfile(here, '..', '..');
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! tail = doc((strfind(doc, marker) + numel(marker)):end);
%! want = regexp(tail, '```text\n(.*?)```', 'tokens', 'once'){1};
%! addpath(fullfile(root, 'matlab', 'examples'));
%! got = evalc('example');
%! want_lines = strsplit(want, "\n");
%! got_lines = strsplit(got, "\n");
%! assert(numel(got_lines), numel(want_lines), 'example output has a different line count');
%! for k = 1:numel(want_lines)
%!   assert(got_lines{k}, want_lines{k}, sprintf('docs/matlab.md output line %d differs', k));
%! end

%!test
%! % Given the document, when the matlab block is read, then it equals the script.
%! here = fileparts(which('test_docs'));
%! root = fullfile(here, '..', '..');
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! block = regexp(doc, '```matlab\n(.*?)```', 'tokens', 'once'){1};
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! assert(block, script);

%!test
%! % Given the list of exports, when the document is read, then it names each function.
%! here = fileparts(which('test_docs'));
%! root = fullfile(here, '..', '..');
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, names] = system(['python3 -I "', gen, '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(names), "\n");
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(doc, ['ricemath.optimsmall.', names{k}, '('])), ...
%!          ['docs/matlab.md does not name ', names{k}]);
%! end

%!test
%! % Given each function section, when its example is read, then the line is in the checked output.
%! here = fileparts(which('test_docs'));
%! root = fullfile(here, '..', '..');
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! tail = doc((strfind(doc, marker) + numel(marker)):end);
%! want = strsplit(regexp(tail, '```text\n(.*?)```', 'tokens', 'once'){1}, "\n");
%! pat = ['checked by `matlab/tests/test_docs.m`\):\n\n```matlab\n.*?```', ...
%!        '\n\n```text\n(.*?)\n```'];
%! parts = regexp(doc, pat, 'tokens');
%! assert(numel(parts) >= 4);
%! for k = 1:numel(parts)
%!   assert(any(strcmp(parts{k}{1}, want)), ['example line not in the output: ', parts{k}{1}]);
%! end
