function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Write the Octave package ricemath-optimsmall-<version>.tar.gz into OUT_DIR.
    %
    %   TARBALL = build_pkg(OUT_DIR, MEX_FILE) stages the package under OUT_DIR and never
    %   writes into the source tree. MEX_FILE is the compiled gateway.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fullfile(here, '..', '..');
    text = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once'){1};
    name = ['ricemath-optimsmall-', version];
    pkg_dir = fullfile(out_dir, name);
    inst = fullfile(pkg_dir, 'inst');
    mkdir(inst);
    mkdir(fullfile(pkg_dir, 'src'));
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.c'), fullfile(pkg_dir, 'src'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), pkg_dir);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(pkg_dir, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), pkg_dir);
    copyfile(fullfile(root, 'LICENSE-APACHE'), pkg_dir);
    gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I "', gen, '" --list']);
    assert(status == 0, 'build_pkg: gen_mex.py --list failed');
    index = ['ricemath >> optimsmall\noptimsmall\n ', ...
             strjoin(strsplit(strtrim(names), "\n"), '\n '), '\n'];
    fid = fopen(fullfile(pkg_dir, 'INDEX'), 'w');
    fprintf(fid, index);
    fclose(fid);
    tar_file = fullfile(out_dir, [name, '.tar']);
    tar(tar_file, name, out_dir);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [name, '.tar.gz']);
end
