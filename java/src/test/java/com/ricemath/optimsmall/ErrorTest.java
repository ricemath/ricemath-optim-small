package com.ricemath.optimsmall;

/** Checks that an error of the library is a Java exception, and that a callback exception comes back. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            System.out.println("FAIL: " + message);
            System.exit(1);
        }
    }

    public static void main(String[] args) throws java.io.IOException {
        if (args.length != 0) {
            loader(args);
            return;
        }
        try {
            OptimSmall.choleskyFactor(new double[] {1, 2, 2, 1}, 2);
            check(false, "no exception for a matrix that is not positive definite");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.NOT_POSITIVE_DEFINITE, "kind " + e.kind());
        }
        try {
            OptimSmall.choleskyFactor(new double[3], 2);
            check(false, "no exception for a bad length");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(!e.field().isEmpty() && !e.reason().isEmpty(), "field and reason are set");
        }
        try {
            OptimSmall.golden(x -> {
                throw new IllegalStateException("from the callback");
            }, 0.0, 5.0, OptimSmall.optionsDefault());
            check(false, "the callback exception did not come back");
        } catch (IllegalStateException e) {
            check(e.getMessage().equals("from the callback"), "callback message");
        }
        check(!OptimSmall.version().isEmpty(), "version");
        System.out.println("error ok");
    }

    private static final class PathCheck {
        private PathCheck() {
        }

        static void check() throws java.io.IOException {
            java.nio.file.Path temp = java.nio.file.Path.of(System.getProperty("java.io.tmpdir"));
            try (var dirs = java.nio.file.Files.list(temp)) {
                var extracted = dirs.filter(p -> p.getFileName().toString().startsWith("ricemath-optim-small"))
                    .toList();
                if (extracted.size() != 1) {
                    throw new AssertionError("expected one extracted library folder: " + extracted);
                }
                var dir = extracted.getFirst();
                if (java.nio.file.Files.getFileStore(dir).supportsFileAttributeView("posix")) {
                    var permissions = java.nio.file.Files.getPosixFilePermissions(dir);
                    if (permissions.stream().anyMatch(p -> p.name().startsWith("GROUP_") || p.name().startsWith("OTHERS_"))) {
                        throw new AssertionError("temporary folder is not private: " + permissions);
                    }
                }
            }
        }
    }

    private static void loader(String[] args) throws java.io.IOException {
        if (args[0].equals("aliases")) {
            String[][] cases = {
                {"Linux", "amd64", "linux-x86_64"},
                {"Linux", "arm64", "linux-aarch64"},
                {"Mac OS X", "x86_64", "macos-x86_64"},
                {"Darwin", "aarch64", "macos-aarch64"},
                {"Windows 11", "AMD64", "windows-x86_64"}
            };
            for (String[] row : cases) {
                System.setProperty("os.name", row[0]);
                System.setProperty("os.arch", row[1]);
                if (!Native.platform().equals(row[2])) {
                    throw new AssertionError("platform alias: " + row[0] + " " + row[1]);
                }
            }
            System.out.println("platform aliases ok");
            return;
        }
        if (args[0].equals("packed")) {
            OptimSmall.version();
            PathCheck.check();
            System.out.println("packed library loaded in a private folder");
            return;
        }
        System.setProperty("os.arch", "missing-test-arch");
        String platform = Native.platform();
        try {
            OptimSmall.version();
            throw new AssertionError("missing platform must fail");
        } catch (OptimSmallException e) {
            if (!e.getMessage().contains(platform) || !e.getMessage().contains(Native.PROPERTY)) {
                throw new AssertionError("missing platform diagnostic: " + e.getMessage(), e);
            }
        }
        System.out.println("missing platform diagnostic ok: " + platform);
    }
}
