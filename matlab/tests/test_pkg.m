function test_pkg()
    % TEST_PKG  The Octave package builds, installs in a temporary prefix and loads.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given build_pkg, when the package is installed in a temporary prefix, then it loads.
%! here = fileparts(which('test_pkg'));
%! root = fullfile(here, '..', '..');
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! old_path = path();
%! old_dir = pwd();
%! c0 = onCleanup(@() restore_state(old_dir, old_path));
%! [before, before_arch] = pkg('prefix');
%! tmp = tempname();
%! mkdir(tmp);
%! confirm = confirm_recursive_rmdir(false);
%! c1 = onCleanup(@() confirm_recursive_rmdir(confirm));
%! c2 = onCleanup(@() rmdir(tmp, 's'));
%! c4 = onCleanup(@() pkg('prefix', before, before_arch));
%! tarball = build_pkg(fullfile(tmp, 'out'), which('ricemath_optimsmall_mex'));
%! assert(exist(tarball, 'file'), 2);
%! pkg('prefix', fullfile(tmp, 'prefix'), fullfile(tmp, 'arch'));
%! pkg('local_list', fullfile(tmp, 'octave_packages'));
%! mkdir(fullfile(tmp, 'prefix'));
%! mkdir(fullfile(tmp, 'arch'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-optimsmall');
%! assert(ricemath.optimsmall.nelder_mead_work_len(3), 25);
%! pkg('unload', 'ricemath-optimsmall');
%! pkg('uninstall', 'ricemath-optimsmall');

function restore_state(old_dir, old_path)
    % RESTORE_STATE  Return to the folder and path that pkg install may have changed.
    cd(old_dir);
    path(old_path);
end
